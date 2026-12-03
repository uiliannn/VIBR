fn main() {
    println!("cargo:rustc-link-arg-cdylib=/DELAYLOAD:vitoriabr-probe-delayed.dll");
    println!("cargo:rustc-link-lib=delayimp");
}
