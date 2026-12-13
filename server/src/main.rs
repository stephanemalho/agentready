use anyhow::Context;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .context("PORT must be a valid port number")?;

    let bind_address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "0.0.0.0".to_string());
    let state = agentready_server::state_from_env().await?;

    let listener = tokio::net::TcpListener::bind((bind_address.as_str(), port))
        .await
        .with_context(|| format!("failed to bind port {port}"))?;

    println!("agentready-server listening on {bind_address}:{port}");

    axum::serve(listener, agentready_server::app(state))
        .await
        .context("server stopped unexpectedly")
}
