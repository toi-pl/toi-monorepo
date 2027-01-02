fn main() {
	println!("cargo::rustc-check-cfg=cfg(anticheat)");
	println!("cargo::rerun-if-changed=src/anticheat");

	if std::path::Path::new("src/anticheat/mod.rs").exists() {
		println!("cargo::rustc-cfg=anticheat");
	}
}
