use std::fs::copy;

use tokio;
use tokio::io::{AsyncReadExt, AsyncWriteExt, split};
mod errors;
use exn::{self, Exn};

use crate::errors::InitError;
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
        // let (mut backend_stream, _) = proxy_listener.accept().await.map_err(|err| {
        //     InitError{message: format!("There was a problem accepting the socket[backend]: {}", err)}
        // })?;

        tokio::spawn(async move {
            // let mut buffer = [0u8; 1024];
            loop {
                // connect to stream to backend
                let mut backend_stream =
                    match tokio::net::TcpStream::connect("127.0.0.1:3000").await {
                        Ok(stream) => stream,
                        Err(e) => {
                            eprintln!("Connection Error: {}", e);
                            break;
                        }
                    };
                let (client_read, client_write) = client_stream.split();
                let (backend_read, backend_write) = backend_stream.split();
                tokio::spawn(async move {
                    copy(client_read, backend_write);
                    copy(backend_read, client_write);
                    Ok(())
                });
            }
        });
    }
}
