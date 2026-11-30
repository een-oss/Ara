fn main() {
    slint_build::compile("ui/app.slint").unwrap();
    // The A logo as the .exe file icon (Explorer, taskbar, Alt-Tab).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=ui/ara.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("ui/ara.ico");
        res.set("ProductName", "ARA");
        res.set("FileDescription", "ARA");
        if let Err(e) = res.compile() {
            // Fail loudly: an exe without the icon is not the requested build.
            panic!("could not embed the icon: {e}");
        }
    }
}
