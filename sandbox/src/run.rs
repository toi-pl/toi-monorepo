use std::process::Stdio;

use wasmtime::{self, Config, Engine, Linker, Module, ResourceLimiter, Store, Trap};
use anyhow::{Result, bail};
use wasmtime_wasi::{I32Exit, WasiCtxBuilder, p1::{self, WasiP1Ctx}, p2::pipe::{MemoryInputPipe, MemoryOutputPipe}};
use tokio::{io::{AsyncRead, AsyncReadExt, AsyncWriteExt}, process::Command};

const CONFIG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/configs/");

#[derive(Debug)]
pub enum RunVerdict {
	Tle,
	Mle,
	Re,
	Ole,
	Ok {
		output:    String,
		time_used: usize,
		max_mem:   usize
	}
}

/// the difference between hard_time_limit and time_limit, 
/// is that time_limit is used to calculate fuel,
/// while the hard_time_limit is checked using the clock.
/// 
/// set hard_time_limit to ~5x the time_limit
pub struct RunConfig {
	hard_time_limit: usize, // in ms
	time_limit:      usize, // in ms
	mem_limit:       usize, // in kb
	ops_per_sec:     usize,  
	output_limit:    usize  // in kb
}

pub enum Language {
	Rust,
	Cpp
}
pub struct Sandbox {
	language: Language,
	code: String,
	engine: Engine,
	module: Option<Module>
}
pub enum CompileResult {
    Ok,
    Ce(String),
}

pub struct WasmState {
	wasi: WasiP1Ctx,
	mem_limit: usize,
	max_mem: usize,
	mle: bool
}

impl ResourceLimiter for WasmState {
	fn memory_growing(
		&mut self,
		_: usize,
		desired: usize,
		_: Option<usize>
	) -> wasmtime::Result<bool> {
		if desired > self.mem_limit * 1024 {
			self.mle = true;
			wasmtime::bail!("MLE");
		}
		self.max_mem = self.max_mem.max(desired);
		Ok(true)
	}

	fn table_growing(
		&mut self,
		_: usize,
		desired: usize,
		_: Option<usize>,
	) -> wasmtime::Result<bool> {
		if desired > 100_000 {
			self.mle = true;
			wasmtime::bail!("MLE");
		}
		Ok(true)
	}
}

async fn read(pipe: impl AsyncRead + Unpin, max: u64) -> Result<Vec<u8>> {
	let mut buf = Vec::new();
	pipe.take(max).read_to_end(&mut buf).await?;
	Ok(buf)
}

impl Sandbox {
    pub fn new(language: Language, code: impl Into<String>) -> Result<Self> {
        let mut config = Config::new();
        config.consume_fuel(true);
        config.epoch_interruption(true);
        Ok(Sandbox { language, code: code.into(), engine: Engine::new(&config)?, module: None })
    }

	pub async fn compile(&mut self) -> Result<CompileResult> {
		let path = match self.language {
			Language::Cpp => CONFIG_PATH.to_string() + "cpp.cfg",
			Language::Rust => CONFIG_PATH.to_string() + "rust.cfg",
		};
		let mut child = Command::new("/usr/bin/nsjail")
			.args(["--config", &path])
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()?;

		let mut stdin = child.stdin.take().unwrap();
		let stdout = child.stdout.take().unwrap();
		let stderr = child.stderr.take().unwrap();


		let input = self.code.as_bytes();
		let f = async move {
			let _ = stdin.write_all(input).await;
			drop(stdin);
		};

		let (_, out, err) = tokio::join!(
			f,
			read(stdout, 64 * 1024 * 1024), // 64Mb max compiled
			read(stderr, 64 * 1024)
		);

		let code = child.wait().await?.code();

		let out = out?;
		let err = err?;

		if code != Some(0) {
			return Ok(CompileResult::Ce(String::from_utf8_lossy(&err).to_string()));
		}

		self.module = Some(Module::from_binary(&self.engine, &out)?);
		std::fs::write("/tmp/debug.wasm", &out)?;
		Ok(CompileResult::Ok)
	}

	pub async fn run(&mut self, input: &str, config: &RunConfig) -> Result<RunVerdict> {

		let module = match self.module {
			Some(ref x) => x,
			None => bail!("compile the program first, skill issue sioworker/dominik")
		};

		let stdout = MemoryOutputPipe::new(1 << 20);
		

		let wasi = WasiCtxBuilder::new()
			.stdin(MemoryInputPipe::new(input.to_string()))
			.stdout(stdout.clone())
			.build_p1();

		let mut store = Store::new(&self.engine, WasmState {
			wasi,
			mem_limit: config.mem_limit,
			max_mem: 0,
			mle: false
		});
		store.fuel_async_yield_interval(Some(10_000))?;
		store.limiter(|s| s);
		let fuel = config.time_limit as u64 * config.ops_per_sec as u64 / 1000;

		store.set_fuel(fuel)?;
		store.set_epoch_deadline((config.hard_time_limit / 10) as u64 + 1);

		let mut linker = Linker::new(&self.engine);
		p1::add_to_linker_async(&mut linker, |ctx: &mut WasmState| &mut ctx.wasi)?;
		
		let instance = linker
			.instantiate_async(&mut store, module)
			.await?;

		let f = instance.get_typed_func::<(), ()>(&mut store, "_start")?;
		let result = f.call_async(&mut store, ()).await;

		if store.data().mle {
			return Ok(RunVerdict::Mle);
		}

		if stdout.contents().len() > config.output_limit * 1024 {
			return Ok(RunVerdict::Ole);
		}

		if let Err(e) = result {
			match e.downcast_ref::<I32Exit>() {
				Some(exit) if exit.0 == 0 => {}
				Some(_) => return Ok(RunVerdict::Re),
				None => return Ok(match e.downcast_ref::<Trap>() {
					Some(Trap::OutOfFuel | Trap::Interrupt) => RunVerdict::Tle,
					_ => RunVerdict::Re
				})
			}
		}
		let used = fuel - store.get_fuel()?;
		Ok(RunVerdict::Ok {
			output: String::from_utf8_lossy(&stdout.contents()).into_owned(),
			time_used: (used * 1000 / config.ops_per_sec as u64) as usize,
			max_mem: store.data().max_mem / 1024,
		})
	}
}


#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox(code: &str) -> Sandbox {
        Sandbox::new(Language::Cpp, code).unwrap()
    }

    #[tokio::test]
    async fn hello_world() {
        let mut s = sandbox(r#"
            #include <iostream>
            int main() { std::cout << "hello world\n"; }
        "#);
        match s.compile().await.unwrap() {
            CompileResult::Ok => (),
            CompileResult::Ce(_) => assert!(false, "run it with sudo")
        }
        match s.run("", &RunConfig {
			hard_time_limit: 1000,
			time_limit: 10,
			mem_limit: 128 * 1024, // 128Mb
			ops_per_sec: 1_000_000_000,
			output_limit: 1000
		}).await.unwrap() {
            RunVerdict::Ok { output, .. } => assert_eq!(output, "hello world\n"),
            other => panic!("{:?}", other),
        }
    }

    #[tokio::test]
    async fn syntax_error() {
        let mut s = sandbox("int main() { x }");
        assert!(matches!(s.compile().await.unwrap(), CompileResult::Ce(_)));
    }

    #[tokio::test]
    async fn infinite_loop() {
        let mut s = sandbox("int main() { for (volatile int i = 0;; i = i + 1); }");
        match s.compile().await.unwrap() {
            CompileResult::Ok => (),
            CompileResult::Ce(_) => assert!(false, "run it with sudo")
        }

        assert!(matches!(s.run("", &RunConfig {
			hard_time_limit: 1000,
			time_limit: 10,
			mem_limit: 128 * 1024, // 128Mb
			ops_per_sec: 1_000_000_000,
			output_limit: 1000
		}).await.unwrap(), RunVerdict::Tle));
    }
}