import { execFileSync } from 'node:child_process';
import { accessSync, constants, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire, Module } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { flipFuses, FuseVersion, FuseV1Options } from '@electron/fuses';

if (process.platform !== 'darwin') throw new Error('This preview can only be packaged on macOS.');
const identity = process.env.MAILPORT_DEVELOPMENT_IDENTITY;
if (!/^[a-f0-9]{40}$/i.test(identity ?? '')) {
  throw new Error('Set MAILPORT_DEVELOPMENT_IDENTITY to the local Apple Development identity fingerprint.');
}
const available = execFileSync('/usr/bin/security', ['find-identity', '-v', '-p', 'codesigning'], { encoding: 'utf8' });
if (!available.split('\n').some(line => line.includes(identity.toUpperCase() + ' "Apple Development:'))) {
  throw new Error('The selected Apple Development identity is unavailable.');
}
const name = 'Mailspring MailPort Preview';
if (!process.argv[2]) throw new Error('Usage: node integrations/mailspring/package-mac-preview.mjs <prepared-mailspring-checkout>');
const checkout = realpathSync(resolve(process.argv[2])).replace(/^\/private\/tmp\//, '/tmp/');
const appDir = join(checkout, 'app');
const buildScript = join(appDir, 'build', 'build.js');
const helper = join(appDir, 'mailport-verify-vault');
accessSync(helper, constants.R_OK | constants.X_OK);
accessSync(join(appDir, 'mailsync'), constants.R_OK | constants.X_OK);
const upstreamRequire = createRequire(buildScript);
const electronPackage = upstreamRequire.resolve('electron/package.json');
const electronDir = dirname(electronPackage);
const electronVersion = JSON.parse(readFileSync(electronPackage, 'utf8')).version;
const electronDist = join(electronDir, 'dist');
if (!existsSync(join(electronDist, 'Electron.app'))) throw new Error(`Installed Electron distribution missing: ${electronDist}`);
const { packager, serialHooks } = upstreamRequire('@electron/packager');
const { sign } = upstreamRequire('@electron/osx-sign');

// Export the upstream options and hooks without running its main function. Fail closed
// if the upstream entry point changes rather than accidentally invoking the real build.
const source = readFileSync(buildScript, 'utf8');
const entry = /main\(\)\.catch\(\(err\) => \{\s*console\.error\(err\);\s*process\.exit\(1\);\s*\}\);\s*$/;
if (!entry.test(source)) throw new Error('Unsupported upstream build.js entry point. Review it before packaging.');
delete process.env.OVERRIDE_TO_INTEL;
const buildModule = new Module(buildScript);
buildModule.filename = buildScript;
buildModule.paths = Module._nodeModulePaths(dirname(buildScript));
buildModule._compile(source.replace(entry, 'module.exports = { buildPackagerOptions, resolveRealSymlinkPaths, runCopySymlinkedPackages, runTranspilers, runWriteCommitHashIntoPackage };'), buildScript);
const upstream = buildModule.exports;
const temp = mkdtempSync(join(tmpdir(), 'mailport-mac-stage-'));
const output = mkdtempSync(join(tmpdir(), 'mailport-mac-preview-'));
try {
  const notices = join(temp, 'licenses');
  mkdirSync(notices);
  const mailport = fileURLToPath(new URL('../..', import.meta.url));
  for (const [source, filename] of [
    [join(checkout, 'LICENSE.md'), 'Mailspring-LICENSE.md'],
    [join(electronDist, 'LICENSE'), 'Electron-LICENSE.txt'],
    [join(electronDist, 'LICENSES.chromium.html'), 'Chromium-LICENSES.html'],
    // Refresh these notices when the pinned Electron dependency changes.
    [fileURLToPath(new URL('./licenses/Mantle-MIT.md', import.meta.url)), 'Mantle-MIT.md'],
    [fileURLToPath(new URL('./licenses/ReactiveObjC-MIT.md', import.meta.url)), 'ReactiveObjC-MIT.md'],
    [join(mailport, 'LICENSE'), 'MailPort-MIT.txt'],
    [join(mailport, 'packages/sdk/THIRD_PARTY_NOTICES.md'), 'MailPort-SDK-NOTICES.md'],
  ]) {
    copyFileSync(source, join(notices, filename));
  }
  // Packager accepts a local ZIP, not the installed unpacked distribution.
  const zip = join(temp, `electron-v${electronVersion}-darwin-${process.arch}.zip`);
  execFileSync('/usr/bin/zip', ['-qry', zip, '.'], { cwd: electronDist, stdio: 'inherit' });
  const entitlements = join(appDir, 'build', 'resources', 'mac', 'entitlements.child.plist');
  const info = join(temp, 'Info.plist');
  writeFileSync(info, `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>NSPrincipalClass</key><string>AtomApplication</string><key>LSMinimumSystemVersion</key><string>13.5</string></dict></plist>\n`);
  const options = upstream.buildPackagerOptions();
  options.ignore.push(/^\/mailport-verify-vault$/);
  upstream.resolveRealSymlinkPaths();
  Object.assign(options, {
    platform: 'darwin', arch: process.arch, name,
    appBundleId: 'org.mailport.mailspring-preview', electronVersion,
    electronZipDir: temp, tmpdir: temp, out: output, overwrite: false,
    protocols: [], extendInfo: info, osxSign: undefined, osxNotarize: undefined,
    extraResource: [join(appDir, 'build', 'resources', 'mac', 'new-mail.mp3'), helper, notices],
    // Packager runs hook arrays concurrently; these must run in order.
    afterCopy: serialHooks([
      upstream.runWriteCommitHashIntoPackage,
      ({ buildPath }) => {
        const file = join(buildPath, 'package.json');
        const metadata = JSON.parse(readFileSync(file, 'utf8'));
        writeFileSync(file, JSON.stringify({ ...metadata, productName: name }));
      },
      upstream.runCopySymlinkedPackages,
      upstream.runTranspilers,
    ]),
  });
  // The upstream commit hook executes git in cwd, never in the checkout's source tree.
  process.chdir(checkout);
  const paths = await packager(options);
  if (paths.length !== 1) throw new Error(`Expected one packaged app; got ${paths.length}`);
  const app = join(paths[0], `${name}.app`);
  const executable = join(app, 'Contents', 'MacOS', name);
  await flipFuses(executable, {
    version: FuseVersion.V1,
    [FuseV1Options.RunAsNode]: false,
    [FuseV1Options.EnableNodeOptionsEnvironmentVariable]: false,
    [FuseV1Options.EnableNodeCliInspectArguments]: false,
    [FuseV1Options.OnlyLoadAppFromAsar]: true,
    [FuseV1Options.EnableEmbeddedAsarIntegrityValidation]: true,
  });
  await sign({
    app, identity, identityValidation: false, preAutoEntitlements: false,
    preEmbedProvisioningProfile: false,
    // These are PDF character maps rather than native executables.
    ignore: [/\.bcmap$/],
    optionsForFile: () => ({ hardenedRuntime: true, timestamp: 'none', entitlements }),
  });
  execFileSync('/usr/bin/codesign', ['--verify', '--deep', '--strict', app], { stdio: 'inherit' });
  console.log(`Preview app: ${app}`);
} catch (error) {
  rmSync(output, { recursive: true, force: true });
  throw error;
} finally {
  rmSync(temp, { recursive: true, force: true });
}
