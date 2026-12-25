use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("wincode read error")]
    WincodeRead(#[from] wincode::error::ReadError),

    #[error("wincode write error")]
    WicodeWrite(#[from] wincode::error::WriteError),

    #[error("io error")]
    Io(#[from] std::io::Error),

    #[error("u32 size error")]
    U32Size(#[from] std::num::TryFromIntError),
}
