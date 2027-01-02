mod parser;

use std::path::Path;

pub use parser::Package;

const DIR: &str = "packages";

pub fn init() -> Vec<Package> {
	let entries = match std::fs::read_dir(DIR) {
		Ok(e) => e,
		Err(e) => {
			warn!("can't read {DIR}/: {e}");
			return Vec::new();
		}
	};

	let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| is_package(p)).collect();
	paths.sort();

	let mut packages = Vec::new();
	for path in paths {
		match parser::parse_file(&path) {
			Ok(p) => {
				debug!("loaded {} ({} tests)", p.name, p.tests.len());
				packages.push(p);
			}
			Err(e) => error!("{}: {e}", path.display()),
		}
	}

	info!("loaded {} packages", packages.len());
	packages
}

fn is_package(path: &Path) -> bool {
	path.is_file() && path.to_string_lossy().ends_with(".tar.zst")
}
