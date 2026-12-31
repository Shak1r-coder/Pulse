use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/pulse.rc");
    println!("cargo:rerun-if-changed=assets/pulse.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let output = dir.join(if msvc { "pulse.res" } else { "pulse.o" });
    let mut command = if msvc {
        let mut rc = Command::new(sdk_compiler());
        rc.args(["/nologo", "/fo"]).arg(&output).arg("pulse.rc");
        rc
    } else {
        let mut rc = Command::new(
            env::var_os("WINDRES").unwrap_or_else(|| "x86_64-w64-mingw32-windres".into()),
        );
        rc.args(["-O", "coff", "-i", "pulse.rc", "-o"]).arg(&output);
        rc
    };
    let result = command
        .current_dir("assets")
        .status()
        .expect("Install Windows SDK rc.exe or set WINDRES for MinGW");
    assert!(result.success(), "Failed to embed Pulse icon");
    println!("cargo:rustc-link-arg={}", output.display());
}

fn sdk_compiler() -> PathBuf {
    if let Some(path) = env::var_os("RC") {
        return path.into();
    }
    let root = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|d| d.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into())
}
