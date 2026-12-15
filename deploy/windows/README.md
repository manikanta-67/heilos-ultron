# ULTRON on Windows

This installer uses a local ULTRON source checkout. The inherited remote one-line installer has been removed because this derivative does not yet have a verified public repository or signed installer URL.

## Install from the source package

1. Extract the complete ULTRON source tree.
2. Open PowerShell in the extracted project directory.
3. Run:

```powershell
.\deploy\windows\install.ps1 -SkipService
```

The script detects the project root from its own location. For a separate source directory, set the new `ULTRON_ROOT` variable or the legacy `OPENJARVIS_ROOT` variable before running the installer. The existing `OPENJARVIS_HOME` data/install location and `OPENJARVIS_*` environment names are retained for compatibility.

The installer copies the source into the legacy `%LOCALAPPDATA%\OpenJarvis\src` location by default, installs dependencies, and can optionally register the existing scheduled task. It excludes `.git`, virtual environments, Node modules, build outputs, `.env`, credential files and local databases from the copy.

## CLI and compatibility

```powershell
uv run ultron init
uv run ultron doctor
uv run ultron chat
```

The `jarvis` CLI alias and the existing Windows scheduled-task name `OpenJarvis` are retained so older scripts and installations continue to work.

## Scheduled task

The existing script remains at `deploy/windows/jarvis-service.ps1`; the task name is retained as a compatibility identifier.

```powershell
$srv = "$env:LOCALAPPDATA\OpenJarvis\src\deploy\windows\jarvis-service.ps1"
powershell -ExecutionPolicy Bypass -File $srv install
powershell -ExecutionPolicy Bypass -File $srv status
powershell -ExecutionPolicy Bypass -File $srv uninstall
```

By default, the task binds to `127.0.0.1`. Do not expose the server on a LAN address without configuring the existing `OPENJARVIS_API_KEY` server-side variable. Never put that secret in a `VITE_` variable or commit `.env`.

## Updating

Update the local source checkout from a trusted ULTRON source archive/repository, then rerun:

```powershell
.\deploy\windows\install.ps1 -Force -SkipService
```

No upstream OpenJarvis repository is pulled automatically.
