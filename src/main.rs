use std::env;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() -> io::Result<()> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_owned());
    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address)?;
    println!("Listening on http://{address}");
    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(error) = handle_connection(stream) {
                        eprintln!("Failed to handle request: {error}");
                    }
                });
            }
            Err(error) => eprintln!("Failed to accept connection: {error}"),
        }
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    const RESPONSE_BODY: &str = "🦀 🦀 🦀 Hello, world! 🦀 🦀 🦀\n";
    let mut request = [0; 1024];
    let _ = stream.read(&mut request)?;
    let response_header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        RESPONSE_BODY.len()
    );
    stream.write_all(response_header.as_bytes())?;
    stream.write_all(RESPONSE_BODY.as_bytes())?;
    stream.flush()
}
