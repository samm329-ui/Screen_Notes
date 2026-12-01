// Embeds the application icon and version strings into the Windows executable.
// Explorer, the taskbar and Alt-Tab all read the icon from the binary itself,
// so no runtime code is involved.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "Screen Notes");
        resource.set("FileDescription", "Screen Notes - floating sticky notes");
        resource.set("LegalCopyright", "MIT licensed");
        resource.set("OriginalFilename", "Screen Notes.exe");
        if let Err(error) = resource.compile() {
            // A missing resource compiler must not break the build; the app
            // still runs, it just falls back to the default icon.
            println!("cargo:warning=could not embed the app icon: {error}");
        }
    }
}
