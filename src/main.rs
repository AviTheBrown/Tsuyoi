use tokio;
mod errors;
use crate::errors::fatal::InitError;
use exn::{self, Exn};

#[tokio::main]
async fn main() -> Result<(), Exn<InitError>> {
    let proxy_listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .map_err(|err| InitError {
            message: format!("There was an issue trying to create the socket: {}", err),
        })?;
    loop {
        let (mut client_stream, _) = proxy_listener.accept().await.map_err(|err| InitError {
            message: format!(
                "There was a problem accepting accepting the socket[cliend]: {}",
                err
            ),
        })?;
        tokio::spawn(async move {
            let mut backend_stream = match tokio::net::TcpStream::connect("127.0.0.1:3000").await {
                Ok(stream) => stream,
                Err(e) => {
                    eprintln!("Connection Error: {}", e);
                    return;
                }
            };
            match tokio::io::copy_bidirectional(&mut client_stream, &mut backend_stream).await {
                Ok(_) => {}
                Err(e) => {
                    eprintln!("There was an error: {}", e);
                }
            }
        });
    }
}
