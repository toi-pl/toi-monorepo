use crate::logger::Level;

pub struct Args {
	pub level: Level,
}

const HELP: &str = "\
Usage: toi [options]

Options:
  -d, --debug    show debug logs
  -t, --trace    show debug and trace logs
  -h, --help     print this help
  -V, --version  print the version";

impl Args {
	pub fn parse() -> Self {
		let mut args = Args { level: Level::Info };

		for a in std::env::args().skip(1) {
			match a.as_str() {
				"-d" | "--debug" => args.level = args.level.max(Level::Debug),
				"-t" | "--trace" => args.level = Level::Trace,
				"-h" | "--help" => {
					println!("{HELP}");
					std::process::exit(0);
				}
				"-V" | "--version" => {
					println!("toi {}", env!("CARGO_PKG_VERSION"));
					std::process::exit(0);
				}
				_ => {
					crate::error!("unknown argument: {a}");
					eprintln!("{HELP}");
					std::process::exit(2);
				}
			}
		}

		args
	}
}
