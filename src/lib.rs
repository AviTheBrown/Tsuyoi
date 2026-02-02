pub mod backend;
pub mod config;
pub mod errors;
pub mod proxy;
pub mod telemetry;
use errors::connection::ConnectionError;
use exn::{self, Exn};

pub async fn run() -> Result<(), Exn<ConnectionError>> {
    let proxy_listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .map_err(|err| ConnectionError {
            message: format!("There was an error trying to bind: {}", err).into(),
        })?;
    loop {
        let (client_stream, _) = proxy_listener
            .accept()
            .await
            .map_err(|err| ConnectionError {
                message: format!(
                    "There was an error trying to accept connection for client: {}",
                    err
                )
                .into(),
            })?;
    }
    Ok(())
}
