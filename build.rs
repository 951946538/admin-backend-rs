use std::process::Command;

fn main() {
    // 编译期捕获 rustc 版本，运行时通过 /health 返回（对齐 Go 版的 runtime.Version()）
    let version = Command::new("rustc")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    println!("cargo:rustc-env=RUSTC_VERSION={version}");
}
