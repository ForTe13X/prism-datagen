//! Build script for PRISM-HYPERION:
//! Auto-detects GCC gfortran (Fortran 2018) & GNU as (x86-64 AVX-512/AVX2) if available,
//! builds a zero-dependency shared library (`prism_fortran.dll` / `libprism_fortran.so` / `.dylib`)
//! next to the crate root / OUT_DIR, and exports `cargo:rustc-cfg=has_fortran_toolchain`.
//! If `gfortran` is not installed on a target machine, the crate still compiles cleanly
//! using the bit-equivalent pure-Rust fallback.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_gfortran(manifest_dir: &Path) -> Option<PathBuf> {
    if let Ok(p) = env::var("PRISM_GFORTRAN") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    let local_win = manifest_dir
        .parent()
        .map(|p| p.join("toolchains").join("mingw64").join("bin").join("gfortran.exe"));
    if let Some(p) = local_win {
        if p.exists() {
            return Some(p);
        }
    }
    for cand in ["gfortran", "gfortran.exe"] {
        if Command::new(cand).arg("--version").output().is_ok() {
            return Some(PathBuf::from(cand));
        }
    }
    None
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(has_fortran_toolchain)");
    println!("cargo:rerun-if-changed=fortran/prism_kernel.f90");
    println!("cargo:rerun-if-changed=asm/prism_simd_x64.S");
    println!("cargo:rerun-if-env-changed=PRISM_GFORTRAN");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let f90_src = manifest_dir.join("fortran").join("prism_kernel.f90");

    if let Some(gf) = find_gfortran(&manifest_dir) {
        let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
        let lib_name = match target_os.as_str() {
            "windows" => "prism_fortran.dll",
            "macos" => "libprism_fortran.dylib",
            _ => "libprism_fortran.so",
        };
        let out_lib = manifest_dir.join(lib_name);
        let mut cmd = Command::new(&gf);
        if let Some(bin_dir) = gf.parent() {
            let cur_path = env::var("PATH").unwrap_or_default();
            let sep = if cfg!(windows) { ";" } else { ":" };
            cmd.env("PATH", format!("{}{}{}", bin_dir.display(), sep, cur_path));
        }
        cmd.args([
            "-O3",
            "-march=native",
            "-funroll-loops",
            "-fno-math-errno",
            "-fno-trapping-math",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-shared",
        ]);
        if target_os == "windows" {
            cmd.arg("-static");
        } else {
            cmd.arg("-fPIC");
        }
        cmd.arg("-o").arg(&out_lib).arg(&f90_src);

        match cmd.status() {
            Ok(st) if st.success() => {
                println!("cargo:rustc-cfg=has_fortran_toolchain");
            }
            Ok(st) => {
                println!("cargo:warning=gfortran exited with status {st}; falling back to pure Rust kernel");
            }
            Err(e) => {
                println!("cargo:warning=gfortran failed ({e}); falling back to pure Rust kernel");
            }
        }
    }
}
