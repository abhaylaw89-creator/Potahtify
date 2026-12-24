fn main() {
    println!("cargo:rerun-if-changed=assets/potahtify.ico");
    #[cfg(windows)]
    {
        winresource::WindowsResource::new()
            .set_icon("assets/potahtify.ico")
            .set("ProductName", "Potahtify")
            .set("FileDescription", "Potahtify Offline Music Player")
            .compile()
            .expect("Could not embed Windows resources");
    }
}
