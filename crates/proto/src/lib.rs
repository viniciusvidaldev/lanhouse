mod control;
mod framed;
mod read_buf;
mod reader;

use crate::{control::tag, reader::Reader};

pub use crate::framed::{Framed, MAX_FRAME, Recv, RecvError};

pub const COORD_PORT: u16 = 21420;

pub trait Message: Sized {
    fn encode(&self, out: &mut Vec<u8>);
    fn decode(buf: &[u8]) -> Result<Self, DecodeError>;
}

pub enum Command {
    Join,
}

impl Message for Command {
    fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::Join => out.push(tag::command::JOIN),
        }
    }

    fn decode(buf: &[u8]) -> Result<Self, DecodeError> {
        let mut r = Reader::new(buf);
        let cmd = match r.get_u8()? {
            tag::command::JOIN => Command::Join,
            other => return Err(DecodeError::UnknownType(other)),
        };
        r.finish()?;
        Ok(cmd)
    }
}

pub enum Event {
    Joined,
}

impl Message for Event {
    fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::Joined => out.push(tag::event::JOINED),
        }
    }

    fn decode(buf: &[u8]) -> Result<Self, DecodeError> {
        let mut r = Reader::new(buf);
        let event = match r.get_u8()? {
            tag::event::JOINED => Event::Joined,
            other => return Err(DecodeError::UnknownType(other)),
        };
        r.finish()?;
        Ok(event)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("message truncated")]
    Truncated,
    #[error("unknown message type {0}")]
    UnknownType(u8),
    #[error("{0} trailing bytes after message")]
    TrailingBytes(usize),
    #[error("frame of {0} bytes exceeds max of {max}", max = MAX_FRAME)]
    FrameTooLarge(usize),
}
