use anyhow::Result;
use std::net::UdpSocket;
mod answer;
mod forwarding;
mod header;
mod question;
mod response;
mod utility;

fn main() -> Result<()> {
    // parse --resolver argument
    let args = std::env::args().collect::<Vec<_>>();
    let resolver_address = if args.len() > 2 && args[1] == "--resolver" {
        Some(args[2].as_str())
    } else {
        None
    };

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {size} bytes from {source}");
                let response = response::respond_to_query(&buf[..size], resolver_address)?;
                udp_socket
                    .send_to(&response, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {e}");
                break;
            }
        }
    }
    Ok(())
}
