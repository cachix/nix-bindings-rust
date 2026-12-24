fn main() {
    println!("cargo:rustc-check-cfg=cfg(nix_at_least, values(\"2.36\"))");
    if pkg_config::Config::new()
        .cargo_metadata(false)
        .atleast_version("2.36")
        .probe("nix-expr-c")
        .is_ok()
    {
        println!("cargo:rustc-cfg=nix_at_least=\"2.36\"");
    }
}
