# Security policy

## Scope

This policy covers ULTRON-specific changes in this source tree. The inherited OpenJarvis implementation and dependencies retain their own security histories and advisories; consult their upstream notices when investigating inherited components.

## Reporting a vulnerability

Do not publish secrets, exploit payloads or private user data in a public issue. Use GitHub's private vulnerability-reporting or security-contact options for the ULTRON repository once it is published. Until a dedicated repository security channel is configured, contact the project owner through the profile at <https://github.com/manikanta-67> and request a private reporting route.

## Security expectations

- Keep provider credentials in the backend credential store; never commit `.env` or credentials files.
- Do not set secret values in `VITE_` variables: these are delivered to browser code.
- The frontend no longer reads `VITE_OPENJARVIS_API_KEY`; the local server token remains user-entered in the existing settings store when required.
- Keep the existing `OPENJARVIS_API_KEY` server-side environment variable name for compatibility.
- Treat the optional Supabase anon key as public and rely on the upstream project's RLS/policy configuration; it is not a private secret.
- Review tool permissions and confirmations before enabling autonomous operations.
- Keep the optional NASM checksum out of security-sensitive code; it is not cryptographic.

## Supported versions

No official ULTRON release channel is configured in this source snapshot. Until releases are published, security fixes should be applied to the checked-out source and validated locally.
