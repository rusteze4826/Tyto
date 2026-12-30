//! Links straight against the DLLs of this Windows; see `link/src/lib.rs`.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // A function the linker mistakes for data would crash at the start; this makes it an error here instead. Those there
    // are, in shell32 and gdi32, come from the toolchain's own import libraries.
    println!("cargo:rustc-link-arg=-Wl,--disable-auto-import");
    println!("cargo:rustc-link-arg=-lshell32");
    println!("cargo:rustc-link-arg=-lgdi32");
    let sys = std::env::var("SystemRoot").unwrap() + r"\System32\";
    for d in ["user32", "gdi32", "advapi32", "ole32", "combase", "oleaut32", "shell32", "d2d1", "d3d11", "dxgi", "dwrite", "dwmapi", "pdh", "version", "propsys", "shcore", "CoreMessaging", "winhttp", "bcrypt", "kernel32", "kernelbase"] {
        println!("cargo:rustc-link-arg={sys}{d}.dll");
    }
}
