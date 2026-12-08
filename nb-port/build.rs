// Links the resources of 3.13's res.rc (icon, manifest, version), pre-built by tools/mkres.py into res/res.o.
fn main() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res").join("res.o");
    println!("cargo:rerun-if-changed=res/res.o");
    println!("cargo:rustc-link-arg-bins={}", p.display());
}
