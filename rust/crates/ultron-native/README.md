# ULTRON native helper crate

This crate adds a small, testable Rust native layer. It reports locally detected x86-64/SSE2/AVX2 capabilities and provides a byte-wise XOR-fold checksum with a safe Rust fallback.

To request optional NASM compilation on an x86-64 target, set `ULTRON_USE_NASM=1` and ensure `nasm` plus the platform archiver are installed before building. A missing NASM toolchain or unsupported target falls back to Rust with a Cargo warning. The assembly routine is bounded by the provided slice length and is **not cryptographic**. Run `cargo bench -p ultron-native --bench checksum` on the target machine before making any performance claim.
