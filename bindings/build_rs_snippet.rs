//! Drop-in `build.rs` snippet for linking `ce-replica-blood` (`libce_replica.a`) into any Rust `ce-net` cell.
//!
//! Supports either:
//! 1. Prebuilt `CE_REPLICA_LIB_DIR` (ideal for CI / Linux offload builds with `BLOOD_CPU=generic`), or
//! 2. Automatic rebuild via `blood build ce_replica --release --opt 3 --emit staticlib`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if let Ok(prebuilt_dir) = env::var("CE_REPLICA_LIB_DIR") {
        println!("cargo:rustc-link-search=native={prebuilt_dir}");
        println!("cargo:rustc-link-lib=static=ce_replica");
        println!("cargo:rerun-if-env-changed=CE_REPLICA_LIB_DIR");
        return;
    }

    let core_dir = env::var("CE_REPLICA_SRC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("../ce-replica-blood"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let out_lib = out_dir.join("libce_replica.a");

    let mut cmd = Command::new(env::var("BLOOD_BIN").unwrap_or_else(|_| "blood".into()));
    cmd.current_dir(&core_dir)
        .args([
            "build",
            "ce_replica",
            "--release",
            "--opt",
            "3",
            "--emit",
            "staticlib",
            "-o",
        ])
        .arg(&out_lib);

    if let Ok(target) = env::var("BLOOD_TARGET") {
        cmd.args(["--target", &target]);
    }
    let status = cmd.status().expect("failed to invoke `blood` compiler");
    assert!(status.success(), "blood staticlib build failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=ce_replica");
    for file in [
        "package.blood",
        "src/router.blood",
        "src/autostart.blood",
        "src/telemetry.blood",
        "src/ffi.blood",
    ] {
        println!("cargo:rerun-if-changed={}", core_dir.join(file).display());
    }
}
