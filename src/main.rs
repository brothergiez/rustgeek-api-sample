use rustgeek::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load()?;
    rustgeek::logging::init_from_config(&config)?;
    let queue = rustgeek::jobs::connect(&config).await?;
    if std::env::var_os("RUSTGEEK_QUEUE_WORK").is_some() {
        return rustgeek_api::jobs::work(config, queue).await;
    }
    rustgeek_api::app::build(config, queue).await?.run().await?;
    Ok(())
}
