use std::hint::black_box;
use std::time::Instant;
use ultron_native::{xor_checksum, xor_checksum_rust};

fn measure(label: &str, checksum: fn(&[u8]) -> u8, data: &[u8], rounds: u32) {
    let started = Instant::now();
    let mut result = 0u8;
    for _ in 0..rounds {
        result ^= checksum(black_box(data));
    }
    println!("{label}: bytes_per_round={} rounds={} elapsed_ms={} checksum={}",
        data.len(), rounds, started.elapsed().as_millis(), result);
}

fn main() {
    let data = vec![0x5Au8; 8 * 1024 * 1024];
    let rounds = 128u32;
    println!("detected_features={:?}", ultron_native::cpu_features());
    measure("portable-rust", xor_checksum_rust, &data, rounds);
    measure("active-backend", xor_checksum, &data, rounds);
}
