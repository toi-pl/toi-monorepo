use std::fmt;
use std::io::{IsTerminal, Write};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Level {
	Error,
	Warn,
	Info,
	Debug,
	Trace,
}

impl Level {
	fn tag(self) -> (&'static str, &'static str) {
		match self {
			Level::Error => ("ERROR", "\x1b[1;31m"),
			Level::Warn => ("WARN ", "\x1b[1;33m"),
			Level::Info => ("INFO ", "\x1b[1;32m"),
			Level::Debug => ("DEBUG", "\x1b[1;34m"),
			Level::Trace => ("TRACE", "\x1b[1;35m"),
		}
	}
}

static MAX: AtomicU8 = AtomicU8::new(Level::Info as u8);

pub fn set_level(l: Level) {
	MAX.store(l as u8, Ordering::Relaxed);
}

fn color() -> bool {
	static C: OnceLock<bool> = OnceLock::new();
	*C.get_or_init(|| {
		let no_color = std::env::var_os("NO_COLOR").is_some();
		let tty = std::io::stderr().is_terminal();
		!no_color && tty
	})
}

pub fn enabled(l: Level) -> bool {
	l as u8 <= MAX.load(Ordering::Relaxed)
}

pub fn module(p: &str) -> &str {
	match p.split_once("::") {
		Some((_, m)) => m,
		None => "core",
	}
}

pub fn log(l: Level, at: &str, args: fmt::Arguments) {
	if !enabled(l) {
		return;
	}

	let (tag, col) = l.tag();
	let mut o = std::io::stderr().lock();

	let _ = if color() {
		writeln!(o, "{col}{tag}\x1b[0m \x1b[2m{at}\x1b[0m {args}")
	} else {
		writeln!(o, "{tag} {at} {args}")
	};
}

/// Some cool macros to be able to use this code w/o importing
#[macro_export]
macro_rules! log {
	($l:expr, target: $t:expr, $($a:tt)+) => {
		$crate::logger::log($l, $t, format_args!($($a)+))
	};
	($l:expr, $($a:tt)+) => {
		$crate::logger::log($l, $crate::logger::module(module_path!()), format_args!($($a)+))
	};
}

#[macro_export]
macro_rules! error {
	($($a:tt)+) => { $crate::log!($crate::logger::Level::Error, $($a)+) };
}

#[macro_export]
macro_rules! warn {
	($($a:tt)+) => { $crate::log!($crate::logger::Level::Warn, $($a)+) };
}

#[macro_export]
macro_rules! info {
	($($a:tt)+) => { $crate::log!($crate::logger::Level::Info, $($a)+) };
}

#[macro_export]
macro_rules! debug {
	($($a:tt)+) => { $crate::log!($crate::logger::Level::Debug, $($a)+) };
}

#[macro_export]
macro_rules! trace {
	($($a:tt)+) => { $crate::log!($crate::logger::Level::Trace, $($a)+) };
}
