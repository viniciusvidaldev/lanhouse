use std::io::{self, Read, Write};

use crate::{DecodeError, Message, read_buf::ReadBuf};

const LEN_SIZE: usize = 4;
const READ_SIZE: usize = 4096;
pub const MAX_FRAME: usize = 64 * 1024;

pub enum Recv<M> {
    Msg(M),
    Closed,
}

enum Next<M> {
    Msg(M),
    NeedMore,
}

pub struct Framed<S> {
    stream: S,
    rbuf: ReadBuf,
    wbuf: Vec<u8>,
}

impl<S: Read + Write> Framed<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            rbuf: ReadBuf::with_capacity(READ_SIZE),
            wbuf: Vec::new(),
        }
    }

    pub fn send<M: Message>(&mut self, msg: &M) -> io::Result<()> {
        self.wbuf.clear();
        self.wbuf.extend_from_slice(&[0; LEN_SIZE]);
        msg.encode(&mut self.wbuf);
        let len = (self.wbuf.len() - LEN_SIZE) as u32;
        self.wbuf[..LEN_SIZE].copy_from_slice(&len.to_be_bytes());
        self.stream.write_all(&self.wbuf)?;
        Ok(())
    }

    pub fn recv<M: Message>(&mut self) -> Result<Recv<M>, RecvError> {
        loop {
            if let Next::Msg(m) = self.try_decode()? {
                return Ok(Recv::Msg(m));
            }
            let n = self.stream.read(self.rbuf.spare(READ_SIZE))?;
            if n == 0 {
                return Ok(Recv::Closed);
            }
            self.rbuf.commit(n);
        }
    }

    fn try_decode<M: Message>(&mut self) -> Result<Next<M>, DecodeError> {
        let rest = self.rbuf.filled();
        let Some(header) = rest.first_chunk::<LEN_SIZE>() else {
            return Ok(Next::NeedMore);
        };
        let len = u32::from_be_bytes(*header) as usize;
        if len > MAX_FRAME {
            return Err(DecodeError::FrameTooLarge(len));
        }
        let Some(payload) = rest.get(LEN_SIZE..LEN_SIZE + len) else {
            return Ok(Next::NeedMore);
        };
        let msg = M::decode(payload)?;
        self.rbuf.consume(LEN_SIZE + len);
        Ok(Next::Msg(msg))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RecvError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("decode: {0}")]
    Decode(#[from] DecodeError),
}
