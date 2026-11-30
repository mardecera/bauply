fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/bauply.ico");
        res.set("ProductName", "Bauply");
        res.set("FileDescription", "Bauply");
        if let Err(err) = res.compile() {
            println!("cargo:warning=no se pudo incrustar el icono Windows: {err}");
        }
    }

    println!("cargo:rerun-if-changed=assets/bauply.ico");
    println!("cargo:rerun-if-changed=assets/bauply.png");
}
