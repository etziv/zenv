use std::io::ErrorKind;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use zenv_core::control::{self, Request};
use zenv_core::paths;
use zenv_native::os;

const LAUNCH_WAIT: Duration = Duration::from_secs(30);
const NOT_RUNNING: u8 = 3;
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    let line = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let request = match Request::parse(&line) {
        Ok(r) => r,
        Err(usage) => {
            eprintln!("{usage}\nExit codes: 0 done, 1 failed, 2 usage, 3 Zenv is not running.");
            return ExitCode::from(USAGE_ERROR);
        }
    };
    let pipe = os::control_pipe(&paths::resolve_home(&os::app_local()));
    let reply = match control::call(&pipe, &line) {
        Err(e) if e.kind() == ErrorKind::NotFound && matches!(request, Request::Start(_)) => launch_and_call(&pipe, &line),
        other => other,
    };
    match reply.map(|raw| control::decode_reply(&raw)) {
        Ok(Ok(text)) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Ok(Err(text)) => {
            eprintln!("{text}");
            ExitCode::FAILURE
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            eprintln!("Zenv is not running. `zenvctl start <service>` opens it.");
            ExitCode::from(NOT_RUNNING)
        }
        Err(e) => {
            eprintln!("Could not reach Zenv: {e}");
            ExitCode::FAILURE
        }
    }
}

fn launch_and_call(pipe: &str, line: &str) -> std::io::Result<String> {
    let exe = std::env::current_exe()?.with_file_name("zenv.exe");
    eprintln!("Zenv is not running; opening {}", exe.display());
    spawn_detached(&exe)?;
    let deadline = Instant::now() + LAUNCH_WAIT;
    loop {
        match control::call(pipe, line) {
            Err(e) if e.kind() == ErrorKind::NotFound && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(250)),
            other => return other,
        }
    }
}

#[cfg(windows)]
fn spawn_detached(exe: &std::path::Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    let spawn = |flags: u32| {
        Command::new(exe).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(flags).spawn()
    };
    let flags = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
    spawn(flags | CREATE_BREAKAWAY_FROM_JOB).or_else(|_| spawn(flags)).map(drop)
}

#[cfg(not(windows))]
fn spawn_detached(exe: &std::path::Path) -> std::io::Result<()> {
    Command::new(exe).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(drop)
}
