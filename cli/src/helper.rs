use crate::{error::AppError, model::Message};
use bytes::{Bytes, BytesMut};

pub fn serialize(msg: &Message) -> Result<Bytes, AppError> {
    let msg_serialized = wincode::serialize(msg)?;
    let msg_size = u32::try_from(msg_serialized.len())?;

    let mut msg_bytes = BytesMut::with_capacity(4 + msg_serialized.len());
    msg_bytes.extend_from_slice(&msg_size.to_be_bytes());
    msg_bytes.extend_from_slice(&msg_serialized);

    Ok(msg_bytes.freeze())
}

pub fn deserialize(msg: Bytes) -> Result<Message, AppError> {
    Ok(wincode::deserialize(&msg[4..])?)
}
