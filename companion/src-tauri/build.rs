fn main() {
    // Cargo runs this script on the build host, so `cfg!(target_os)` would describe the host.
    // Check the build target instead; that also covers cross compiling to Windows on Linux.
    // The desktop app builds for Windows and macOS; Linux builds only the pure core.
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("windows") | Ok("macos")
    ) {
        tauri_build::build()
    }
}
