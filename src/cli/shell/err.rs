pub type Result<T, E = Error> = core::result::Result<T, E>;

pub enum Error {
    #[error(transparent)]
    ExecErrorr(anyhow::Error),

    #[error(transparent)]
    IOError(anyhow::Error),

    #[error(transparent)]
    UnknowError(anyhow::Error),
}
