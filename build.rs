fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/opensc.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/opensc.ico")
            .set("ProductName", "ZAIKIN Interactive")
            .set("FileDescription", "ZAIKIN Interactive Launcher")
            .compile()
            .expect("compile Windows icon and version resource");
    }
}
