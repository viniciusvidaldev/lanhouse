pub mod blocking;
pub mod tokio;

use crate::{DecodeError, EncodeError, Message, read_buf::ReadBuf};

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

struct Core {
    rbuf: ReadBuf,
    wbuf: Vec<u8>,
}

impl Core {
    pub fn new() -> Self {
        Self {
            rbuf: ReadBuf::with_capacity(READ_SIZE),
            wbuf: Vec::new(),
        }
    }

    pub fn spare(&mut self) -> &mut [u8] {
        self.rbuf.spare(READ_SIZE)
    }

    pub fn commit(&mut self, n: usize) {
        self.rbuf.commit(n);
    }

    pub fn encode<M: Message>(&mut self, msg: &M) -> Result<&[u8], EncodeError> {
        self.wbuf.clear();
        self.wbuf.extend_from_slice(&[0; LEN_SIZE]);
        msg.encode(&mut self.wbuf);
        let len = self.wbuf.len() - LEN_SIZE;
        if len > MAX_FRAME {
            return Err(EncodeError::FrameTooLarge(len));
        }
        let len_slice = (len as u32).to_be_bytes();
        self.wbuf[..LEN_SIZE].copy_from_slice(&len_slice);
        Ok(&self.wbuf)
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
