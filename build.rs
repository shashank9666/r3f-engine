fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/engine.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/engine.ico")
            .set("ProductName", "R3F Engine")
            .set("FileDescription", "R3F Engine")
            .set("OriginalFilename", "r3f-engine.exe")
            .compile()
            .expect("Could not compile Windows icon and version metadata");
    }
}
