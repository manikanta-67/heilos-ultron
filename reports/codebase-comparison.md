# Original source versus ULTRON comparison

## Scope and method

The baseline is the uploaded `OpenJarvis-main.zip`. The final figures cover the transformed checkout, excluding build output directories, virtual environments, dependency folders and Python caches. Source lines count newline-delimited text in the primary language extensions; they are not a measure of engineering quality or test coverage.

| Metric | Original uploaded ZIP | ULTRON checkout |
|---|---:|---:|
| Files | 2,240 | 2,271 |
| Total uncompressed bytes | 105,502,799 | 105,503,613 |
| Source files across counted languages | 1,725 | 1,733 |
| Source lines across counted languages | 403,833 | 403,762 |

## Language distribution

| Language | Original files | Original lines | ULTRON files | ULTRON lines |
|---|---:|---:|---:|---:|
| Bash | 15 | 2,238 | 16 | 2,273 |
| CSS3 | 3 | 2,003 | 3 | 2,003 |
| HTML5 | 4 | 949 | 4 | 949 |
| JavaScript | 3 | 269 | 3 | 269 |
| PowerShell | 2 | 834 | 2 | 851 |
| Python | 1,451 | 336,768 | 1,453 | 336,593 |
| Rust | 137 | 33,864 | 140 | 34,008 |
| TypeScript | 110 | 26,908 | 110 | 26,710 |
| x86-64 Assembly | 0 | 0 | 2 | 106 |

## Engineering changes

- Product identity and frontend presentation changed to ULTRON; the existing React/Tauri/Python application was retained rather than replaced with a static mockup.
- The new CLI aliases and UI labels use ULTRON while keeping the `openjarvis` Python namespace, `jarvis` CLI alias, data directory, localStorage keys and environment variable names for compatibility.
- The `ultron-native` crate adds a portable Rust checksum utility, CPU feature reporting, an optional NASM implementation, a PyO3 bridge, tests and a benchmark comparing the Rust fallback with the active backend.
- Local-source install/bootstrap flows no longer clone the upstream OpenJarvis repository by default.
- Automatic desktop and CLI updates are disabled by default until ULTRON has its own signed release and package channel.
- Provider secrets remain in the backend credential store. The client no longer embeds `VITE_OPENJARVIS_API_KEY` at build time.
- No external Python, JavaScript/TypeScript or Rust runtime dependency was added. `ultron-native` adds one local workspace crate with no third-party crate dependencies.

## Interpretation

The source size changed because the product adds original graphics, new documentation, release-safety changes, and a small native component. No artificial source expansion was attempted. The size and line-count changes are not presented as a quality score. See `quality-assurance.md` for tested and untested areas. No coverage percentage, runtime benchmark, or performance improvement is claimed.
