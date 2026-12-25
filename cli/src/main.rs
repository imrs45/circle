mod model;
mod error;

use crate::{model::Message};

#[tokio::main]
async fn main() {
    let msg = Message {
        username: "tester1".to_string(),
        message: "test this message".to_string(),
    };

    println!("{msg:?}");
}
