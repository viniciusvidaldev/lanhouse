use proto::{Command, Event, Recv, tokio::Framed};
use tokio::net::{TcpListener, TcpStream};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(("127.0.0.1", proto::COORD_PORT)).await?;

    loop {
        let (stream, addr) = listener.accept().await?;

        tokio::spawn(async move {
            let s = Session::new(stream);
            if let Err(e) = s.run().await {
                eprintln!("{addr}: {e}");
            }
        });
    }
}

struct Session {
    framed: Framed<TcpStream>,
}

impl Session {
    fn new(stream: TcpStream) -> Self {
        Self {
            framed: Framed::new(stream),
        }
    }

    async fn run(mut self) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            match self.framed.recv::<Command>().await? {
                Recv::Msg(Command::Join) => {
                    println!("received a join");
                    self.framed.send(&Event::Joined).await?;
                }
                Recv::Closed => {
                    println!("client closed the connection");
                    return Ok(());
                }
            }
        }
    }
}
