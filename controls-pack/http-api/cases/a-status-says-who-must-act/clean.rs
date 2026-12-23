use http_controls::answer::ApiError;
pub enum AppError { Missing, Full }
impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self {
        match e { AppError::Missing => Self::NotFound, AppError::Full => Self::Conflict { code: "full" } }
    }
}
fn main() {}
