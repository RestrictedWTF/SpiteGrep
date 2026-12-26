use std::{env, path::PathBuf, process::Command};

fn build(command: &mut Command) {
    assert!(
        command.status().expect("compiler unavailable").success(),
        "{command:?}"
    );
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let hwy = env::var("HIGHWAY_DIR").expect("set HIGHWAY_DIR to Highway 1.4.0");
    let ispc = env::var("ISPC").unwrap_or_else(|_| "ispc".into());
    for key in ["HIGHWAY_DIR", "ISPC"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    for src in ["native", "build.rs", &format!("{hwy}/hwy")] {
        println!("cargo:rerun-if-changed={src}");
    }
    let scalar = out.join("scalar.obj");
    let highway = out.join("highway.obj");
    let spmd = out.join("ispc.obj");
    build(
        Command::new(env::var("RUSTC").unwrap())
            .args([
                "native/scalar.rs",
                "--edition=2024",
                "--crate-type=lib",
                "--emit=obj",
                "-Cpanic=abort",
                "-Copt-level=3",
                "-Ctarget-cpu=x86-64-v3",
                "-Cno-vectorize-loops",
                "-Cno-vectorize-slp",
                "-o",
            ])
            .arg(&scalar),
    );
    build(
        Command::new("clang++")
            .args([
                "-std=c++17",
                "-O3",
                "-fno-exceptions",
                "-fno-rtti",
                "-DNDEBUG",
                "-march=x86-64-v3",
                "-maes",
                "-mpclmul",
                "-DHWY_COMPILE_ONLY_STATIC",
                "-I",
                &hwy,
                "-c",
                "native/highway.cc",
                "-o",
            ])
            .arg(&highway),
    );
    build(
        Command::new(ispc)
            .args([
                "native/bytes.ispc",
                "--arch=x86-64",
                "--target=avx2-i8x32",
                "-O3",
                "-o",
            ])
            .arg(&spmd),
    );
    for obj in [scalar, highway, spmd] {
        println!("cargo:rustc-link-arg={}", obj.display());
    }
    println!("cargo:rustc-link-arg=/OPT:NOICF");
    println!("cargo:rustc-link-arg=/MAP");
}
