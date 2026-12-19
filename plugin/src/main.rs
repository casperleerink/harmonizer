use std::process::ExitCode;

fn main() -> ExitCode {
    if nice_plug::nice_export_standalone::<harmonizer::Harmonizer>() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
