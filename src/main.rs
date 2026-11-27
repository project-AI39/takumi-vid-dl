#[tokio::main]
async fn main() {
    match takumi_vid_dl::bootstrap::run().await {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            std::process::exit(1);
        }
    }
}
