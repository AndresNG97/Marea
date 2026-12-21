fn main() {
    println!("cargo:rerun-if-changed=../../assets/marea.ico");
    winresource::WindowsResource::new()
        .set_icon_with_id("../../assets/marea.ico", "1")
        .set("ProductName", "Marea")
        .set("FileDescription", "Marea (motor de fondos)")
        .compile()
        .expect("resources");
}
