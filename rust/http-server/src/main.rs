#![forbid(unsafe_code)]

fn main() -> std::io::Result<()> {
    // Listen on loopback and accept one TCP connection.
    let listener = std::net::TcpListener::bind("127.0.0.1:7878")?;

    
    // Accept the first incoming connection
    // let (_socket, addr) = listener.accept()?;
    // println!("new client at: {}", addr);
    
    match listener.accept() {
        // _socket owns the server's end of connection and is a TCPstream
        // addr describes the client which was just accepted's network identity and is a SocketAddr
        Ok((_socket, addr)) => println!("new client: {addr:?}"),
        Err(e) => println!("couldn't get client: {e:?}"),
    } // addr drops here

    Ok(())
} // listener drops here
