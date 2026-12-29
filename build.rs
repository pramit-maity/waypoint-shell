use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=waypoint.rc");
    println!("cargo:rerun-if-changed=../../installer/waypoint.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let obj = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let path = out.join("waypoint.res");
        assert!(
            Command::new("rc.exe")
                .args(["/nologo", "/fo"])
                .arg(&path)
                .arg("waypoint.rc")
                .status()
                .expect("Run from a Visual Studio Developer PowerShell with Windows SDK")
                .success()
        );
        path
    } else {
        let path = out.join("waypoint.o");
        let prefix = if cfg!(windows) {
            ""
        } else {
            "x86_64-w64-mingw32-"
        };
        let mut cmd = Command::new(format!("{prefix}windres"));
        if let Ok(cc) = env::var("CC_x86_64_pc_windows_gnu") {
            cmd.arg(format!("--preprocessor={cc}")).args([
                "--preprocessor-arg=-E",
                "--preprocessor-arg=-xc",
                "--preprocessor-arg=-DRC_INVOKED",
            ]);
        }
        assert!(
            cmd.args(["-i", "waypoint.rc", "-O", "coff", "-o"])
                .arg(&path)
                .status()
                .expect("MinGW windres")
                .success()
        );
        path
    };
    println!("cargo:rustc-link-arg-bin=waypoint={}", obj.display());
}
