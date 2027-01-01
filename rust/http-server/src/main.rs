use std::io::Read;
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    // listen on loopback and accept one TCP connection
    let listener = TcpListener::bind("127.0.0.1:7878")?;

    match listener.accept() {
        Ok((mut socket, addr)) => {
            println!("new client: {addr:?}");

            let mut buf = [0u8; 8];
            let n = socket.read(&mut buf)?;
            println!("read {n} bytes: {:?}", &buf[..n]);

            // let mut data = Vec::new();
            // socket.read_to_end(&mut data)?;
            // println!("{} bytes: {:?}", data.len(), data);
        }
        Err(e) => println!("couldn't get client: {e:?}"),
    }

    Ok(())
}
