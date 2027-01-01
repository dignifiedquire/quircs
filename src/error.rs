use thiserror::Error;

#[derive(Debug, Error)]
pub enum DecodeError {
    #[error("Invalid grid size")]
    InvalidGridSize,
    #[error("Invalid version")]
    InvalidVersion,
    #[error("ECC failure")]
    DataEcc,
    #[error("Format data ECC failure")]
    FormatEcc,
    #[error("Unknown data type")]
    UnkownDataType,
    #[error("Data overflow")]
    DataOverflow,
    #[error("Data underflow")]
    DataUnderflow,
}

#[derive(Debug, Error)]
pub enum ExtractError {
    #[error("Out of bounds")]
    OutOfBounds,
}
