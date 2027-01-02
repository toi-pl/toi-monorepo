use std::collections::BTreeMap;
use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use ruzstd::decoding::StreamingDecoder;
use serde::Deserialize;

#[allow(dead_code)]
pub struct Package {
	pub name: String,
	pub conf: Conf,
	pub docs: Docs,
	pub tests: Vec<Test>,
	pub prog: BTreeMap<String, Vec<u8>>,
}

#[allow(dead_code)]
#[derive(Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Conf {
	pub title: String,
	pub time_limit_ms: u64,
	pub memory_limit_mb: u64,
}

#[allow(dead_code)]
pub struct Docs {
	pub stmt: String,
	pub input: String,
	pub output: String,
	pub scoring: Option<String>,
	pub notes: Option<String>,
	pub examples: Option<String>,
	pub extra: BTreeMap<String, Vec<u8>>,
}

#[allow(dead_code)]
pub struct Test {
	pub name: String,
	pub input: Vec<u8>,
	pub output: Vec<u8>,
}

#[derive(Debug)]
pub enum Error {
	Io(io::Error),
	Zstd(String),
	Missing(&'static str),
	NotText(String),
	Conf(String),
	Unpaired(String),
	NoTests,
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		match self {
			Error::Io(e) => write!(f, "{e}"),
			Error::Zstd(e) => write!(f, "zstd: {e}"),
			Error::Missing(p) => write!(f, "missing {p}"),
			Error::NotText(p) => write!(f, "{p} is not valid utf-8"),
			Error::Conf(e) => write!(f, "pkg.conf: {e}"),
			Error::Unpaired(t) => write!(f, "test {t} has no matching .in/.out"),
			Error::NoTests => write!(
				f,
				"no in/ and out/, so prog/ needs a generator (gen*) and a solution (sol*)"
			),
		}
	}
}

impl From<io::Error> for Error {
	fn from(e: io::Error) -> Self {
		Error::Io(e)
	}
}

pub fn parse_file(path: &Path) -> Result<Package, Error> {
	let file = BufReader::new(File::open(path)?);
	let name = path.file_name().unwrap_or_default().to_string_lossy();
	let name = name.strip_suffix(".tar.zst").unwrap_or(&name).to_string();

	parse(name, file)
}

pub fn parse(name: String, archive: impl Read) -> Result<Package, Error> {
	let files = unpack(archive)?;
	build(name, files)
}

fn unpack(archive: impl Read) -> Result<BTreeMap<String, Vec<u8>>, Error> {
	let zstd = StreamingDecoder::new(archive).map_err(|e| Error::Zstd(e.to_string()))?;
	let mut tar = tar::Archive::new(zstd);
	let mut files = BTreeMap::new();

	for entry in tar.entries()? {
		let mut entry = entry?;
		if !entry.header().entry_type().is_file() {
			continue;
		}

		let path = entry.path()?.to_string_lossy().trim_start_matches("./").to_string();
		let mut data = Vec::new();
		entry.read_to_end(&mut data)?;
		files.insert(path, data);
	}

	Ok(files)
}

fn build(name: String, mut files: BTreeMap<String, Vec<u8>>) -> Result<Package, Error> {
	let mut text = |path: &'static str| -> Result<Option<String>, Error> {
		match files.remove(path) {
			Some(data) => String::from_utf8(data)
				.map(Some)
				.map_err(|_| Error::NotText(path.to_string())),
			None => Ok(None),
		}
	};

	let conf = text("pkg.conf")?.ok_or(Error::Missing("pkg.conf"))?;
	let conf: Conf = toml::from_str(&conf).map_err(|e| Error::Conf(e.message().to_string()))?;
	let stmt = text("docs/stmt.tex")?.ok_or(Error::Missing("docs/stmt.tex"))?;
	let input = text("docs/in.tex")?.ok_or(Error::Missing("docs/in.tex"))?;
	let output = text("docs/out.tex")?.ok_or(Error::Missing("docs/out.tex"))?;
	let scoring = text("docs/scoring.tex")?;
	let notes = text("docs/notes.tex")?;
	let examples = text("docs/examples.tex")?;

	let mut ins = BTreeMap::new();
	let mut outs = BTreeMap::new();
	let mut prog = BTreeMap::new();
	let mut extra = BTreeMap::new();

	for (path, data) in files {
		if let Some(t) = path.strip_prefix("in/").and_then(|p| p.strip_suffix(".in")) {
			ins.insert(t.to_string(), data);
		} else if let Some(t) = path.strip_prefix("out/").and_then(|p| p.strip_suffix(".out")) {
			outs.insert(t.to_string(), data);
		} else if let Some(p) = path.strip_prefix("prog/") {
			prog.insert(p.to_string(), data);
		} else if let Some(p) = path.strip_prefix("docs/") {
			extra.insert(p.to_string(), data);
		} else {
			warn!("{name}: ignoring unknown file {path}");
		}
	}

	let mut tests = Vec::new();
	for (t, input) in ins {
		let output = outs.remove(&t).ok_or_else(|| Error::Unpaired(t.clone()))?;
		tests.push(Test { name: t, input, output });
	}
	if let Some(t) = outs.into_keys().next() {
		return Err(Error::Unpaired(t));
	}

	if tests.is_empty() {
		let has = |key: &str| prog.keys().any(|p| p.to_lowercase().contains(key));
		if !has("gen") || !has("sol") {
			return Err(Error::NoTests);
		}
	}

	let docs = Docs {
		stmt,
		input,
		output,
		scoring,
		notes,
		examples,
		extra,
	};
	Ok(Package {
		name,
		conf,
		docs,
		tests,
		prog,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use ruzstd::encoding::{CompressionLevel, compress_to_vec};

	fn pack(files: &[(&str, &str)]) -> Vec<u8> {
		let mut tar = tar::Builder::new(Vec::new());
		for (path, data) in files {
			let mut header = tar::Header::new_gnu();
			header.set_size(data.len() as u64);
			header.set_mode(0o644);
			header.set_cksum();
			tar.append_data(&mut header, path, data.as_bytes()).unwrap();
		}
		compress_to_vec(&tar.into_inner().unwrap()[..], CompressionLevel::Fastest)
	}

	const CONF: &str = "title = \"Sum\"\ntime_limit_ms = 1000\nmemory_limit_mb = 256\n";

	const BASE: [(&str, &str); 4] = [
		("pkg.conf", CONF),
		("docs/stmt.tex", "stmt"),
		("docs/in.tex", "in"),
		("docs/out.tex", "out"),
	];

	fn with(extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
		BASE.iter().chain(extra).copied().collect()
	}

	#[test]
	fn parses_tests() {
		let files = with(&[
			("in/a1.in", "1 2"),
			("out/a1.out", "3"),
			("docs/notes.tex", "n"),
			("prog/sol.cpp", "x"),
		]);
		let p = parse("abc".into(), &pack(&files)[..]).unwrap();

		assert_eq!(p.name, "abc");
		assert_eq!(
			p.conf,
			Conf {
				title: "Sum".into(),
				time_limit_ms: 1000,
				memory_limit_mb: 256
			}
		);
		assert_eq!(p.docs.stmt, "stmt");
		assert_eq!(p.docs.notes.as_deref(), Some("n"));
		assert_eq!(p.docs.scoring, None);
		assert_eq!(p.tests.len(), 1);
		assert_eq!(p.tests[0].name, "a1");
		assert_eq!(p.tests[0].input, b"1 2");
		assert_eq!(p.tests[0].output, b"3");
		assert!(p.prog.contains_key("sol.cpp"));
	}

	#[test]
	fn generators_instead_of_tests() {
		let files = with(&[("prog/gen.py", "g"), ("prog/sol.cpp", "s")]);
		assert!(parse("abc".into(), &pack(&files)[..]).unwrap().tests.is_empty());
	}

	#[test]
	fn no_tests_no_generators() {
		let files = with(&[("prog/sol.cpp", "s")]);
		assert!(matches!(parse("abc".into(), &pack(&files)[..]), Err(Error::NoTests)));
	}

	#[test]
	fn missing_stmt() {
		let files = [("pkg.conf", CONF), ("docs/in.tex", "i"), ("docs/out.tex", "o")];
		assert!(matches!(
			parse("abc".into(), &pack(&files)[..]),
			Err(Error::Missing("docs/stmt.tex"))
		));
	}

	#[test]
	fn unpaired_test() {
		let files = with(&[("in/a1.in", "1"), ("in/a2.in", "2"), ("out/a1.out", "1")]);
		assert!(matches!(parse("abc".into(), &pack(&files)[..]), Err(Error::Unpaired(t)) if t == "a2"));
	}

	#[test]
	fn not_zstd() {
		assert!(matches!(parse("abc".into(), &b"nope"[..]), Err(Error::Zstd(_))));
	}

	fn with_conf(conf: &'static str) -> Vec<(&'static str, &'static str)> {
		let mut files = with(&[("in/a1.in", "1"), ("out/a1.out", "1")]);
		files[0] = ("pkg.conf", conf);
		files
	}

	#[test]
	fn conf_missing_field() {
		let files = with_conf("title = \"Sum\"\ntime_limit_ms = 1000\n");
		assert!(matches!(parse("abc".into(), &pack(&files)[..]), Err(Error::Conf(e)) if e.contains("memory_limit_mb")));
	}

	#[test]
	fn conf_unknown_field() {
		let files = with_conf("title = \"Sum\"\ntime_limit_ms = 1000\nmemory_limit_mb = 256\ntme = 1\n");
		assert!(matches!(parse("abc".into(), &pack(&files)[..]), Err(Error::Conf(e)) if e.contains("tme")));
	}

	#[test]
	fn conf_not_toml() {
		let files = with_conf("this is not toml");
		assert!(matches!(parse("abc".into(), &pack(&files)[..]), Err(Error::Conf(_))));
	}
}
