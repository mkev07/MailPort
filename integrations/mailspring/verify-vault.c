// Built into the dedicated macOS preview. The accepted Unix socket is passed
// as fd 3; no path, process name, PID or requirement comes from the caller.
#include <Security/Security.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

#ifndef MAILPORT_VAULT_REQUIREMENT
#error Supply the trusted Vault signing requirement at build time.
#endif

int main(void) {
    audit_token_t token;
    socklen_t len = sizeof(token);
    uid_t uid;
    gid_t gid;
    if (getpeereid(3, &uid, &gid) || uid != getuid() ||
        getsockopt(3, SOL_LOCAL, LOCAL_PEERTOKEN, &token, &len) || len != sizeof(token))
        return 1;

    CFDataRef data = CFDataCreate(NULL, (const UInt8 *)&token, sizeof(token));
    if (!data) return 1;
    const void *keys[] = {kSecGuestAttributeAudit};
    const void *values[] = {data};
    CFDictionaryRef attrs = CFDictionaryCreate(NULL, keys, values, 1, NULL, NULL);
    SecCodeRef guest = NULL;
    SecRequirementRef requirement = NULL;
    if (!attrs || SecCodeCopyGuestWithAttributes(NULL, attrs, 0, &guest) ||
        SecRequirementCreateWithString(CFSTR(MAILPORT_VAULT_REQUIREMENT), 0, &requirement))
        return 1;
    return SecCodeCheckValidity(guest, 0, requirement) == errSecSuccess ? 0 : 1;
}
