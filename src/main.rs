mod args;
mod logger;

fn main() {
    let args = args::Args::parse();
    logger::set_level(args.level);

    info!("Hello, cruel world of practicing programming!");
    warn!("this is a warning");
    error!("this is an error: {}", 12);
    debug!("debug");
    trace!("trace");
}
