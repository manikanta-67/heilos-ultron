//! Portable native helpers for ULTRON.
//!
//! The optional NASM routine is a deliberately small byte-processing example.
//! XOR-fold checksums are not cryptographic and are not suitable for security decisions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuFeatures {
    pub target_x86_64: bool,
    pub sse2: bool,
    pub avx2: bool,
    pub nasm_backend_enabled: bool,
}

/// Report only CPU/backend features that can be detected locally.
pub fn cpu_features() -> CpuFeatures {
    #[cfg(target_arch = "x86_64")]
    {
        CpuFeatures {
            target_x86_64: true,
            sse2: std::is_x86_feature_detected!("sse2"),
            avx2: std::is_x86_feature_detected!("avx2"),
            nasm_backend_enabled: cfg!(ultron_nasm_enabled),
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        CpuFeatures {
            target_x86_64: false,
            sse2: false,
            avx2: false,
            nasm_backend_enabled: false,
        }
    }
}

/// Return the XOR of every byte in `data`.
///
/// This routine is bounded by the input slice length and has a portable Rust fallback.
/// The optional assembly entry point is used only when the build script successfully
/// compiled and linked it. It is not a cryptographic checksum.
pub fn xor_checksum_rust(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |acc, byte| acc ^ byte)
}

pub fn xor_checksum(data: &[u8]) -> u8 {
    #[cfg(all(target_arch = "x86_64", ultron_nasm_enabled))]
    {
        extern "C" {
            fn ultron_xor_checksum(data: *const u8, len: usize) -> u64;
        }
        // SAFETY: `data.as_ptr()` is valid for exactly `data.len()` bytes for the
        // duration of the call. The NASM function reads no bytes beyond that length.
        return unsafe { ultron_xor_checksum(data.as_ptr(), data.len()) as u8 };
    }

    #[cfg(not(all(target_arch = "x86_64", ultron_nasm_enabled)))]
    {
        xor_checksum_rust(data)
    }
}

#[cfg(test)]
mod tests {
    use super::{cpu_features, xor_checksum, xor_checksum_rust};

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(xor_checksum(&[]), 0);
    }

    #[test]
    fn checksum_is_xor_of_all_bytes() {
        assert_eq!(xor_checksum(&[0x10, 0x20, 0x30]), 0x00);
        assert_eq!(xor_checksum(b"ULTRON"), b"ULTRON".iter().fold(0, |a, b| a ^ b));
    }

    #[test]
    fn handles_qword_and_tail_lengths() {
        for len in 0..40 {
            let bytes: Vec<u8> = (0..len).map(|n| (n * 17 + 9) as u8).collect();
            let expected = bytes.iter().fold(0u8, |acc, byte| acc ^ byte);
            assert_eq!(xor_checksum_rust(&bytes), expected, "Rust length {len}");
            assert_eq!(xor_checksum(&bytes), expected, "active backend length {len}");
        }
    }

    #[test]
    fn reports_detected_features() {
        let features = cpu_features();
        assert_eq!(features.target_x86_64, cfg!(target_arch = "x86_64"));
        assert!(!features.nasm_backend_enabled || features.target_x86_64);
    }
}
