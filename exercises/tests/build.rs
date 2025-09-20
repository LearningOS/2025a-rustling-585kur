//! This is the build script for both tests7 and tests8.
//!
//! You should modify this file to make both exercises pass.

// build.rs
fn main() {
    // 处理 tests7 相关逻辑（格式改为 cargo:KEY=VALUE）
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    println!("cargo:TEST_FOO=Your command here with {}", timestamp);

    // 【关键】启用 "pass" 特性（格式：cargo:rustc-cfg=feature="pass"）
    println!("cargo:rustc-cfg=feature=\"pass\"");
}
