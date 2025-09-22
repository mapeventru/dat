use async_trait::async_trait;
use domain::errors::ApiError;
use uuid::Uuid;

#[async_trait]
pub trait AbstractUseCase<M, T> {
    async fn execute(&self, id: Uuid, message: M) -> Result<T, ApiError>;
}
