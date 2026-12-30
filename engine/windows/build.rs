//! The icon, the version and the manifest go into the .exe. Only Windows has the tool for it: built from anywhere else it is only checked.
fn main() {
    println!("cargo:rerun-if-changed=face/Warren.ico"); println!("cargo:rerun-if-changed=face/Warren.manifest");
    #[cfg(windows)] {
        let mut r = winresource::WindowsResource::new(); r.set_icon_with_id("face/Warren.ico", "1").set_manifest_file("face/Warren.manifest").set("ProductName", "Warren").set("FileDescription", "Warren").set("CompanyName", "WatSocial").set("OriginalFilename", "Warren.exe").set("InternalName", "Warren");
        r.compile().expect("rc.exe, from the Windows SDK, puts the icon in");
    }
}
