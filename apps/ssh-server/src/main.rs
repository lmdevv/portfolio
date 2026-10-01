mod config;
mod handler;
mod pty;
mod server;
mod smoke;

use clap::Parser;

#[tokio::main(worker_threads = 2)]
async fn main() {
    let config = config::Config::parse();
    let result = async {
        config.validate()?;
        if config.check {
            smoke::check(&config).await
        } else {
            server::run(config).await
        }
    }
    .await;
    if let Err(error) = result {
        eprintln!("portfolio-ssh-server: {error:#}");
        std::process::exit(1);
    }
}
