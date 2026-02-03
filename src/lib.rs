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
        tokio::spawn(async move {
            let Ok((mut client_stream, addr_)) =
                proxy_listener
                    .accept()
                    .await
                    .map_err(|err| ConnectionError {
                        message: format!(
                            "There was an error trying to accept connection for client: {}",
                            err
                        )
                        .into(),
                    }) else {
                        return ;
                    };
        });
        tokio::spawn(async move {
            let mut backend_stream = match tokio::net::TcpStream::connect("127.0.0.1:3030").await {
                Ok(stream) => stream,
                Err(e) => {
                    eprintln!("Connection Error: {}", e);
                    return;
                }
            };
            match tokio::io::copy_bidirectional(&mut client_stream, &mut backend_stream).await {
                Ok(_) => {}
                Err(e) => {
                    eprintln!("There was an error: {}", e)
                }
            }
        });
tokio::spawn(async {        match tokio::signal::ctrl_c().await {
            Ok(_) => {
                println!("\nControl C Pressed!")
            }
            Err(e) => eprintln!("Disconnected: {}", e),
        }
})        tokio::select! {}
    }
    Ok(())
}
