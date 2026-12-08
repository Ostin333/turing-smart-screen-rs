// SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    println!("cargo:rerun-if-changed=../../res/icons/monitor-icon-17865/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("../../res/icons/monitor-icon-17865/icon.ico")
        .set("FileDescription", "Turing System Monitor configuration")
        .set("ProductName", "Turing System Monitor")
        .set("LegalCopyright", "GPL-3.0-or-later");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=Cannot embed Windows resources: {error}");
    }
}