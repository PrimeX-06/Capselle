fn main() {
    println!("cargo:rerun-if-changed=../../assets/capselle.ico");
    println!("cargo:rerun-if-changed=capselle.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("capselle.rc", embed_resource::NONE)
            .manifest_required()
            .expect("Capselle application icon resource must compile");
    }
}
