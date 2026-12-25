mod error;
mod helper;
mod model;

use crate::{
    error::AppError,
    helper::{deserialize, serialize},
    model::Message,
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let msg = Message {
        username: "tester1".to_string(),
        message: "test this message".to_string(),
    };

    println!("{msg:?}");

    let msg_s = serialize(&msg)?;
    let msg_d = deserialize(msg_s)?;

    println!("{msg_d:?}");
    Ok(())
}
