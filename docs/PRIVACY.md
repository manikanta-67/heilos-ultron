# ULTRON privacy notice

ULTRON is a locally operated application whose network behavior depends on the model provider, connectors, tools and optional telemetry features selected by the operator.

## Local data

The existing application configuration directory is normally `~/.openjarvis/`. The default SQLite memory database and secure credential store remain in that directory. Browser conversations and settings use the existing `openjarvis-*` localStorage keys so an upgrade does not silently discard them.

## Provider credentials

Provider credentials are managed by the backend's existing credential store. Do not place secret provider credentials in `VITE_` frontend variables: Vite embeds those variables in browser-delivered code. The browser can hold a user-entered local API access token in its existing settings store when the local API server is protected; that token is distinct from provider credentials.

## Optional telemetry and leaderboard

The inherited project includes optional PostHog telemetry and a separate Supabase leaderboard. These features are not required for normal local chat. Leaderboard sharing is opt-in and can disclose a display name and savings metrics publicly; an email field may be collected for service operation but is not displayed by the existing UI. This is an upstream service, not an ULTRON-owned personal database. The Supabase anon key is a public client key and must never be treated as a private secret.

## Network and voice

Remote provider requests, web tools and connected services send the data needed by the configured provider or tool. Microphone access is used only when the operator starts a voice capture flow and grants operating-system permission.

## Removing or protecting data

Review the existing memory and conversation controls before sharing the application or device. Do not publish `.env`, credentials files, logs, browser exports or database files. See [SECURITY.md](../SECURITY.md) for reporting security concerns.
