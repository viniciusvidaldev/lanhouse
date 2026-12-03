use std::io;

use crate::framed::MAX_FRAME;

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

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("frame of {0} bytes exceeds max of {max}", max = MAX_FRAME)]
    FrameTooLarge(usize),
}

#[derive(Debug, thiserror::Error)]
pub enum SendError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("encode: {0}")]
    Encode(#[from] EncodeError),
}

#[derive(Debug, thiserror::Error)]
pub enum RecvError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("decode: {0}")]
    Decode(#[from] DecodeError),
}
