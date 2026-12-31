"""Sign a local Mac Vault preview with its protected Keychain entitlements."""
import datetime
import fnmatch
import hashlib
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile


def matching_profiles(identity, bundle_id):
    explicit = os.environ.get("MAILPORT_VAULT_PROVISIONING_PROFILE")
    if explicit:
        profiles = [Path(explicit).expanduser()]
    else:
        roots = (
            Path.home() / "Library/Developer/Xcode/UserData/Provisioning Profiles",
            Path.home() / "Library/MobileDevice/Provisioning Profiles",
        )
        profiles = [profile for root in roots for profile in root.glob("*.provisionprofile")]
    now = datetime.datetime.now(datetime.timezone.utc).replace(tzinfo=None)
    for path in profiles:
        try:
            signed = subprocess.check_output(
                ["/usr/bin/security", "cms", "-D", "-i", path], stderr=subprocess.DEVNULL
            )
            profile = plistlib.loads(signed)
        except (OSError, ValueError, subprocess.CalledProcessError):
            continue
        allowed = profile.get("Entitlements", {})
        team = allowed.get("com.apple.developer.team-identifier")
        if not team or "OSX" not in profile.get("Platform", []):
            continue
        app_id = team + "." + bundle_id
        pattern = allowed.get("com.apple.application-identifier", "")
        if not fnmatch.fnmatchcase(app_id, pattern):
            continue
        if not any(fnmatch.fnmatchcase(app_id, group) for group in allowed.get("keychain-access-groups", [])):
            continue
        if identity.lower() not in {
            hashlib.sha1(cert).hexdigest() for cert in profile.get("DeveloperCertificates", [])
        }:
            continue
        expires = profile.get("ExpirationDate")
        if not expires or expires <= now:
            continue
        yield pattern == app_id, expires, path, {
            "com.apple.application-identifier": app_id,
            "com.apple.developer.team-identifier": team,
            "keychain-access-groups": [app_id],
        }


def main():
    if len(sys.argv) != 2:
        raise SystemExit("Usage: sign-vault-preview.py '/path/to/MailPort Vault.app'")
    app = Path(sys.argv[1]).resolve()
    identity = os.environ.get("MAILPORT_DEVELOPMENT_IDENTITY", "")
    if not re.fullmatch(r"[a-fA-F0-9]{40}", identity):
        raise SystemExit("Set MAILPORT_DEVELOPMENT_IDENTITY to an Apple Development identity fingerprint.")
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    if info.get("CFBundleIdentifier") != "org.mailport.vault":
        raise SystemExit("Expected the MailPort Vault bundle.")
    candidates = list(matching_profiles(identity, info["CFBundleIdentifier"]))
    if not candidates:
        raise SystemExit("Install a matching macOS development provisioning profile with Keychain access.")
    _, _, profile, keychain = max(candidates, key=lambda match: match[:2])
    base = Path(__file__).resolve().parents[2] / "apps/vault/src-tauri/Entitlements.plist"
    entitlements = {**plistlib.loads(base.read_bytes()), **keychain}
    shutil.copyfile(profile, app / "Contents/embedded.provisionprofile")
    with tempfile.TemporaryDirectory(prefix="mailport-entitlements-") as directory:
        path = Path(directory) / "entitlements.plist"
        path.write_bytes(plistlib.dumps(entitlements))
        subprocess.run(["/usr/bin/codesign", "--force", "--options", "runtime",
                        "--timestamp=none", "--entitlements", path, "--sign", identity, app], check=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)


if __name__ == "__main__":
    main()
