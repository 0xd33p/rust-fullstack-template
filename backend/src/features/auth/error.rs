use crate::error::AppError;

#[derive(Debug, thiserror::Error)]
pub(crate) enum AuthError {
    #[error("an account with this email already exists")]
    EmailTaken,
    #[error("invalid email or password")]
    InvalidCredentials,
    #[error("no valid session")]
    Unauthenticated,
    #[error("password hashing failed: {0}")]
    Hash(String),
    #[error("could not generate a session token: {0}")]
    Token(String),
    #[error("session expiry timestamp overflowed")]
    ExpiryOverflow,
    #[error("background task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

impl From<AuthError> for AppError {
    fn from(e: AuthError) -> Self {
        match e {
            AuthError::EmailTaken => Self::Conflict {
                code: "auth.email_taken",
                detail: "An account with this email already exists.".to_owned(),
            },
            AuthError::InvalidCredentials => Self::Unauthorized {
                code: "auth.invalid_credentials",
            },
            AuthError::Unauthenticated => Self::Unauthorized {
                code: "auth.unauthenticated",
            },
            AuthError::Db(e) => Self::from(e),
            other @ (AuthError::Hash(_)
            | AuthError::Token(_)
            | AuthError::ExpiryOverflow
            | AuthError::Join(_)) => Self::internal(other),
        }
    }
}
