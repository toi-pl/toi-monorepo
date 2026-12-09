use crate::logger::Level;

pub struct Args {
	pub level: Level,
	pub port: u16,
}

const HELP: &str = "\
Usage: toi [options]

Options:
  -d, --debug    show debug logs
  -t, --trace    show debug and trace logs
  -p, --port N   port to serve on (default: 8080)
  -h, --help     print this help
  -V, --version  print the version";

impl Args {
	pub fn parse() -> Self {
		let mut args = Args {
			level: Level::Info,
			port: 8080,
		};
		let mut it = std::env::args().skip(1);

		while let Some(a) = it.next() {
			match a.as_str() {
				"-d" | "--debug" => args.level = args.level.max(Level::Debug),
				"-t" | "--trace" => args.level = Level::Trace,
				"-p" | "--port" => match it.next().and_then(|p| p.parse().ok()) {
					Some(p) => args.port = p,
					None => {
						crate::error!("--port needs a number between 0 and 65535");
						std::process::exit(2);
					}
				},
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
