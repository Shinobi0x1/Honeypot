
use std::net::{TcpListener, TcpStream};
use std::io::{Write, Error};
use std::time::{SystemTime, UNIX_EPOCH};


fn handle_client(mut stream: TcpStream) -> Result<(), Error>{

    println!("Incoming connection from: {}", stream.peer_addr()?);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();
    println!("Connection established at: {:?}", timestamp);
    stream.write_all(b"Welcome to the malicious server!")?;
    Ok(())
        
}


fn main() {
     let listener = TcpListener::bind("127.0.0.1:8080").expect("Could not bind");

     for stream in listener.incoming() {
        match stream {
            Err(e) => { eprintln!("Failed: {}", e)}
            Ok(stream) => {
                handle_client(stream)
                .unwrap_or_else(|error| eprintln!("{:?}", error));
            }

        }
     }
} 


What should I name this
