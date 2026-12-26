use std::{env, path::PathBuf, process::Command};
fn run(tool: &str, args: &[&str]) {
    assert!(
        Command::new(tool)
            .args(args)
            .status()
            .expect("missing native compiler")
            .success(),
        "{tool} failed"
    );
}
fn main() {
    if env::var_os("CARGO_FEATURE_NATIVE").is_none() {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let hwy = env::var("HIGHWAY_DIR").expect("set HIGHWAY_DIR");
    let ispc = env::var("ISPC").unwrap_or_else(|_| "ispc".into());
    for key in ["ISPC", "HIGHWAY_DIR"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    for path in ["native", "build.rs", &format!("{hwy}/hwy")] {
        println!("cargo:rerun-if-changed={path}");
    }
    let cpp = out.join("pairs.obj");
    let spmd = out.join("lanes.obj");
    let lib = out.join("classifiers.lib");
    run(
        "clang++",
        &[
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
            "native/pairs.cc",
            "-o",
            cpp.to_str().unwrap(),
        ],
    );
    run(
        &ispc,
        &[
            "native/lanes.ispc",
            "--arch=x86-64",
            "--target=avx2-i8x32",
            "-O3",
            "-o",
            spmd.to_str().unwrap(),
        ],
    );
    run(
        "llvm-lib",
        &[
            &format!("/out:{}", lib.display()),
            cpp.to_str().unwrap(),
            spmd.to_str().unwrap(),
        ],
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=classifiers");
}
