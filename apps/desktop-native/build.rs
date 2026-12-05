fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/relay-icon.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/relay-icon.ico")
            .set("ProductName", "Relay")
            .set("FileDescription", "Relay Desktop API client")
            .compile()
            .expect("embed the Windows icon and version information");
    }
}
