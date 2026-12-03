mod control;
mod error;
mod framed;
mod read_buf;
mod reader;

use crate::{control::tag, reader::Reader};

pub use crate::{
    error::{DecodeError, EncodeError, RecvError, SendError},
    framed::{MAX_FRAME, Recv, blocking, tokio},
};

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
