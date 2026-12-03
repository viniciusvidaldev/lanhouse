use std::net::TcpStream;

use proto::{Command, Event, Recv, blocking::Framed};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stream = TcpStream::connect(("127.0.0.1", proto::COORD_PORT))?;
    let mut framed = Framed::new(stream);
    framed.send(&Command::Join)?;

    loop {
        match framed.recv::<Event>()? {
            Recv::Msg(Event::Joined) => println!("someone joined"),
            Recv::Closed => {
                println!("coordinator closed the connection");
                return Ok(());
            }
        }
    }
}
