# Optional x86-64 Assembly component

`ultron_xor_checksum.asm` implements a small byte-wise XOR-fold checksum routine. It is **not cryptographic** and must not be used for authentication, integrity signatures, or secret verification.

The `ultron-native` Rust crate calls this routine only when `ULTRON_USE_NASM=1`, the target is x86-64, NASM is present, and the object can be linked. Otherwise it uses the portable Rust implementation. The wrapper validates the byte-slice boundary before crossing FFI; the assembly loop is length-bounded and does not allocate memory.

The optional routine is intentionally narrow. It is not enabled by default, and no performance advantage is claimed until the benchmark is run on the target machine.
