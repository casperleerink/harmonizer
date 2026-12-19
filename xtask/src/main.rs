use std::{
    env,
    process::{Command, ExitCode},
};

fn main() -> nice_plug_xtask::Result<ExitCode> {
    if env::args().nth(1).as_deref() != Some("verify") {
        nice_plug_xtask::main()?;
        return Ok(ExitCode::SUCCESS);
    }
    for args in [
        &["fmt", "--all", "--check"][..],
        &["clippy", "--locked", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"],
        &["test", "--locked", "--workspace"],
    ] {
        if !Command::new(env!("CARGO")).args(args).status()?.success() {
            return Ok(ExitCode::FAILURE);
        }
    }
    Ok(ExitCode::SUCCESS)
}
