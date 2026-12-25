mod error;
mod helper;
mod model;

use crate::{
    error::AppError,
    helper::{deserialize, serialize},
    model::Message,
};

use bytes::BytesMut;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, tcp::OwnedReadHalf},
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let msg = Message {
        username: "tester1".to_string(),
        message: "test this message".to_string(),
    };

    let msg_s = serialize(&msg)?;

    let stream = TcpStream::connect("127.0.0.1:5050").await?;
    let (mut reader, mut writer) = stream.into_split();

    writer.write_all(&msg_s).await?;

    tokio::spawn(async move {
        if let Err(e) = listen_server(&mut reader).await {
            eprintln!("error: {e}");
        }
    });
    loop {}
}

async fn listen_server(reader: &mut OwnedReadHalf) -> Result<(), AppError> {
    loop {
        let mut payload = [0u8; 4];

        match reader.read_exact(&mut payload).await {
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    return Err(AppError::Io(e));
                }
            }
            Ok(_) => {
                let payload_size = u32::from_be_bytes(payload) as usize;
                let mut msg_buf = BytesMut::zeroed(payload_size);
                reader.read_exact(&mut msg_buf).await?;

                let msg: Message = deserialize(msg_buf.freeze())?;
                println!("{msg:?}");
            }
        }
    }
}
