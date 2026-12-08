mod parser;

pub fn init() {
	parser::parse();
	debug!("package initialized");
}
