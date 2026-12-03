use std::{
    net::{TcpListener, TcpStream},
    thread,
};

use proto::{Command, Event, Framed, Recv};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(("127.0.0.1", proto::COORD_PORT))?;

    loop {
        let (stream, addr) = match listener.accept() {
            Ok(conn) => conn,
            Err(e) => {
                eprintln!("accept failed: {e}");
                continue;
            }
        };

        thread::spawn(move || {
            let handle = Handle::new(stream);
            if let Err(e) = handle.run() {
                eprintln!("{addr}: {e}");
            }
        });
    }
}

struct Handle {
    framed: Framed<TcpStream>,
}

impl Handle {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            framed: Framed::new(stream),
        }
    }

    pub fn run(mut self) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            match self.framed.recv::<Command>()? {
                Recv::Msg(Command::Join) => {
                    println!("received a join");
                    self.framed.send(&Event::Joined)?;
                }
                Recv::Closed => {
                    println!("client closed the connection");
                    return Ok(());
                }
            }
        }
    }
}
