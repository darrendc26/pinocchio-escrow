use thiserror::Error;
use pinocchio::program_error::ProgramError;

#[derive(Debug, Error)]
pub enum PinocchioError {
    #[error("Invalid account owner")]
    InvalidAccountOwner,
    #[error("Invalid owner")]
    InvalidOwner,
    #[error("Invalid account data")]
    InvalidAccountData,
    #[error("Invalid address")]
    InvalidAddress,
}

impl From<PinocchioError> for ProgramError {
    fn from(e: PinocchioError) -> Self {
        ProgramError::Custom(e as u32)
    }
}
