mod args;
#[macro_use]
mod logger;
#[cfg(anticheat)]
#[rustfmt::skip]
mod anticheat;
mod package;
mod server;

#[cfg(anticheat)]
const DB: &str = "toi.db";

#[tokio::main]
async fn main() {
	let args = args::Args::parse();
	logger::set_level(args.level);
	info!("anticheat: {}", if cfg!(anticheat) { "enabled" } else { "disabled" });

	#[cfg(anticheat)]
	let ac = match anticheat::Anticheat::open(DB) {
		Ok(ac) => ac.router(),
		Err(e) => {
			error!("can't open {DB}: {e}");
			std::process::exit(1);
		}
	};
	#[cfg(not(anticheat))]
	let ac = axum::Router::new();

	let _packages = package::init();
	info!("Hello, cruel world of practicing programming!");

	if let Err(e) = server::run(args.port, ac).await {
		error!("server failed: {e}");
		std::process::exit(1);
	}

	// warn!("this is a warning");
	// error!("this is an error: {}", 12);
	// debug!("debug");
	// trace!("trace");
}
