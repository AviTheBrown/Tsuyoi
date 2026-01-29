use tokio;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
mod errors;
use exn::{self, Exn, ResultExt};

use crate::errors::InitError;
#[tokio::main]
async fn main() -> Result<(), Exn<InitError>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .map_err(|err| InitError {
            message: format!("There was an error trying to bind to the address: {}", err).into(),
        })?;
    loop {
        let (mut stream, _) = listener.accept().await.or_raise(|| InitError {
            message: "There was an error making a connection".into(),
        })?;
        tokio::spawn(async move {
            let mut buffer = [0u8; 1024];
            loop {
                match stream.read(&mut buffer).await {
                    Ok(bytes) => {
                        if bytes == 0 {
                            eprintln!("Client Disconnected");
                            break;
                        }
                        let _ = stream.write(&buffer[0..bytes]).await;
                    }
                    Err(e) => {
                        eprintln!("Read Error: {}", e);
                        break;
                    }
                }
            }
        });
    }
}
