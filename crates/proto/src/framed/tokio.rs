use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::{
    Message, Recv, RecvError, SendError,
    framed::{Core, Next},
};

pub struct Framed<S> {
    stream: S,
    core: Core,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Framed<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            core: Core::new(),
        }
    }

    pub async fn send<M: Message>(&mut self, msg: &M) -> Result<(), SendError> {
        let bytes = self.core.encode(msg)?;
        self.stream.write_all(bytes).await?;
        Ok(())
    }

    pub async fn recv<M: Message>(&mut self) -> Result<Recv<M>, RecvError> {
        loop {
            if let Next::Msg(m) = self.core.try_decode()? {
                return Ok(Recv::Msg(m));
            }
            let n = self.stream.read(self.core.spare()).await?;
            if n == 0 {
                return Ok(Recv::Closed);
            }
            self.core.commit(n);
        }
    }
}
