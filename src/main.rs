#[tokio::main]
async fn main() {
    if let Err(error) = takumi_vid_dl::bootstrap::run().await {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}
