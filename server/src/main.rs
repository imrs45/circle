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
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:5050").await?;

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("new client added: {addr:?}");

        tokio::spawn(async move {
            if let Err(e) = handle_socket(socket).await {
                eprintln!("{e}");
            }
        });
    }
}

async fn handle_socket(socket: TcpStream) -> Result<(), AppError> {
    let (mut reader, mut writer) = socket.into_split();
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

                let msg_de = serialize(&msg)?;
                writer.write_all(&msg_de).await?;
            }
        }
    }
}
