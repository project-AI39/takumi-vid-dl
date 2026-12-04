// CLI entry point. The console subsystem is kept so PowerShell waits for the
// process and standard output is inherited from the launching shell.
fn main() {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async {
        if let Err(error) = app_lib::app::run().await {
            eprintln!("error: {error:#}");
            std::process::exit(1);
        }
    });
}
