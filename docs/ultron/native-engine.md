# ULTRON native engine

The main Rust workspace already provides the project's native backend through the existing PyO3 extension. The new `ultron-native` crate is an additional, independently testable utility layer; it does not replace any upstream Rust crate.

## Portable API

- `xor_checksum(&[u8]) -> u8` returns the XOR of all bytes, selecting NASM only when built and otherwise falling back to Rust.
- `xor_checksum_rust(&[u8]) -> u8` is the portable reference implementation used by the benchmark.
- `cpu_features()` reports whether the target is x86-64 and whether SSE2/AVX2 are detected.
- The Rust implementation is always available.

## Optional NASM backend

Set `ULTRON_USE_NASM=1` while building an x86-64 target. The build script looks for `nasm` and the platform archiver. If either is missing or the target is unsupported, Cargo reports a warning and continues with the Rust fallback.

The assembly routine uses a pointer/length ABI, does not allocate memory, and does not read beyond the provided length. The operation is a non-cryptographic XOR-fold checksum. It must never be used for authentication, signatures, password storage or integrity decisions.

## Benchmarking

Run `cargo bench -p ultron-native --bench checksum --manifest-path rust/Cargo.toml`. Record CPU, OS, Rust version, NASM version and whether the NASM backend was enabled with any published measurement. No speedup is claimed in this source snapshot.
