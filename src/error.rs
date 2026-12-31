#[derive(thiserror::Error, Debug)]
pub(crate) enum AppError {
    #[error("missing args")]
    MissingArgs,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("no last element ")]
    NoLastElement,
    #[error("path doesnt exist")]
    PathNotExist,

    #[error("worng file type")]
    WrongFileType,
}

pub(crate) type Result<T> = std::result::Result<T, AppError>;
