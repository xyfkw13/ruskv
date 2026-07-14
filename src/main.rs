use anyhow::Result;

mod client;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("client") => {
            let addr = args.get(2).map_or("127.0.0.1:6379", |s| s.as_str());
            client::run(addr).await?
        }
        Some("server") => {
            let addr = args.get(2).map_or("127.0.0.1:6379", |s| s.as_str());
            kvstore::server::run(addr).await?
        }
        _ => kvstore::server::run("127.0.0.1:6379").await?,
    }
    Ok(())
}
