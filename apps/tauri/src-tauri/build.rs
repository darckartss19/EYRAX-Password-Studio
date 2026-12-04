fn main() {
    println!("cargo:rerun-if-changed=../ui");
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .windows_attributes(
                tauri_build::WindowsAttributes::new()
                    .app_manifest(include_str!("windows-manifest.xml")),
            )
            .app_manifest(tauri_build::AppManifest::new().commands(&["dispatch"])),
    )
    .expect("Tauri build configuration");
}
