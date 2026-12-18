use std::{env, net::SocketAddr};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()
        .expect("BIND_ADDR invalide");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("gant prêt sur http://{addr}");
    axum::serve(listener, gant::app())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
