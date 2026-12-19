use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/favicon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj_path = out_dir.join("app_res.o");

    let windres_candidates = [
        "windres",
        "x86_64-w64-mingw32-windres",
        r"C:\Users\MASHRA~1\AppData\Local\MICROS~1\WinGet\Packages\BRECHT~1.SOU\mingw64\bin\windres.exe",
    ];

    for bin in windres_candidates {
        if let Ok(status) = Command::new(bin)
            .current_dir(&manifest_dir)
            .args([
                "-i",
                "assets/app.rc",
                "-I",
                "assets",
                "-o",
                obj_path.to_str().unwrap(),
                "-O",
                "coff",
            ])
            .status()
        {
            if status.success() {
                println!("cargo:rustc-link-arg-bin=nacodex={}", obj_path.display());
                return;
            }
        }
    }

    panic!("Failed to compile Windows icon resource (assets/app.rc) with windres");
}
