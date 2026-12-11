use std::io::Write;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        return print_openapi();
    }
    match api::run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            fatal(&format!("fatal: {e}"));
            ExitCode::FAILURE
        }
    }
}

fn print_openapi() -> ExitCode {
    let doc = match api::app::openapi().to_pretty_json() {
        Ok(doc) => doc,
        Err(e) => {
            fatal(&format!("cannot serialise OpenAPI document: {e}"));
            return ExitCode::FAILURE;
        }
    };
    match writeln!(std::io::stdout(), "{doc}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            fatal(&format!("cannot write OpenAPI document to stdout: {e}"));
            ExitCode::FAILURE
        }
    }
}

#[expect(
    clippy::print_stderr,
    reason = "tracing may not be initialised for startup failures"
)]
fn fatal(message: &str) {
    eprintln!("{message}");
}
