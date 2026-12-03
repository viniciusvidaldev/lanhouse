use std::io::{self, Read, Write};

use crate::{
    Message, Recv, RecvError, SendError,
    framed::{Core, Next},
};

pub struct Framed<S> {
    stream: S,
    core: Core,
}

impl<S: Read + Write> Framed<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            core: Core::new(),
        }
    }

    pub fn send<M: Message>(&mut self, msg: &M) -> Result<(), SendError> {
        let bytes = self.core.encode(msg)?;
        self.stream.write_all(bytes)?;
        Ok(())
    }

    pub fn recv<M: Message>(&mut self) -> Result<Recv<M>, RecvError> {
        loop {
            if let Next::Msg(m) = self.core.try_decode()? {
                return Ok(Recv::Msg(m));
            }
            let n = match self.stream.read(self.core.spare()) {
                Ok(0) => return Ok(Recv::Closed),
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            };
            self.core.commit(n);
        }
    }
}
