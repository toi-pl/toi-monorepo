mod args;
#[macro_use]
mod logger;
mod package;
mod server;

#[tokio::main]
async fn main() {
	let args = args::Args::parse();
	logger::set_level(args.level);
	let _packages = package::init();
	info!("Hello, cruel world of practicing programming!");

	if let Err(e) = server::run(args.port).await {
		error!("server failed: {e}");
		std::process::exit(1);
	}

	// warn!("this is a warning");
	// error!("this is an error: {}", 12);
	// debug!("debug");
	// trace!("trace");
}
