// Icône et informations de version intégrées à l'exe Windows.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // windres (chaîne GNU) refuse les chemins avec espaces : on copie l'icône dans OUT_DIR.
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
        let icon = out.join("icon.ico");
        let _ = std::fs::copy("icons/icon.ico", &icon);
        println!("cargo:rerun-if-changed=icons/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon(&icon.to_string_lossy())
            .set("ProductName", "Legacy Mod Manager")
            .set("FileDescription", "Legacy Mod Manager")
            .set("LegalCopyright", "Licence MIT");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icône non intégrée : {e}");
        }
    }
}
