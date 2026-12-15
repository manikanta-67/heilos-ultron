use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(ultron_nasm_enabled)");
    println!("cargo:rerun-if-env-changed=ULTRON_USE_NASM");
    println!("cargo:rerun-if-changed=src/asm/xor_checksum.asm");

    if env::var("ULTRON_USE_NASM").ok().as_deref() != Some("1") {
        return;
    }

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if target_arch != "x86_64" {
        println!("cargo:warning=NASM backend requested, but target is not x86-64; using Rust fallback");
        return;
    }

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let format = match target_os.as_str() {
        "windows" => "win64",
        "macos" => "macho64",
        _ => "elf64",
    };

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let object = out_dir.join("ultron_xor_checksum.o");
    let archive = if target_env == "msvc" {
        out_dir.join("ultron_asm.lib")
    } else {
        out_dir.join("libultron_asm.a")
    };

    let nasm = Command::new("nasm")
        .arg("-f")
        .arg(format)
        .arg("-o")
        .arg(&object)
        .arg("src/asm/xor_checksum.asm")
        .status();
    match nasm {
        Ok(status) if status.success() => {}
        Ok(status) => {
            println!("cargo:warning=NASM exited with {status}; using portable Rust fallback");
            return;
        }
        Err(error) => {
            println!("cargo:warning=NASM unavailable ({error}); using portable Rust fallback");
            return;
        }
    }

    let archive_status = if target_env == "msvc" {
        Command::new("lib.exe")
            .arg("/NOLOGO")
            .arg(format!("/OUT:{}", archive.display()))
            .arg(&object)
            .status()
    } else {
        Command::new(env::var("AR").unwrap_or_else(|_| "ar".to_string()))
            .arg("crs")
            .arg(&archive)
            .arg(&object)
            .status()
    };

    match archive_status {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-search=native={}", out_dir.display());
            println!("cargo:rustc-link-lib=static=ultron_asm");
            println!("cargo:rustc-cfg=ultron_nasm_enabled");
            println!("cargo:warning=ULTRON optional NASM backend enabled");
        }
        Ok(status) => println!("cargo:warning=Native archiver exited with {status}; using Rust fallback"),
        Err(error) => println!("cargo:warning=Native archiver unavailable ({error}); using Rust fallback"),
    }
}
