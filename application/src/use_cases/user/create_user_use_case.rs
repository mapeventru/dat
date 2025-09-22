use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::{Identifier, UserID};
use domain::{
    dto::{commands::user::UserCreationData, requests::user::UserCreationRequest},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::user_repository::UserRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct CreateUserUseCase<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> CreateUserUseCase<'a, 'b, ID, R, L> {
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateUserUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger>
    AbstractUseCase<UserCreationRequest, UserID<ID>> for CreateUserUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        request: UserCreationRequest,
    ) -> Result<UserID<ID>, ApiError> {
        self.logger
            .info(request_id, &format!("User create request: {:#?}", request));
        let user_creation_data = match UserCreationData::from_request(request) {
            Ok(data) => data,
            Err(mut e) => {
                e.add_message_prefix("Failed to create User");
                self.logger.warn(request_id, &e.get_error_message());
                return Err(e);
            }
        };
        let creation_result = self.repository.create(user_creation_data).await;
        match creation_result {
            Ok(user_id) => {
                self.logger.info(
                    request_id,
                    &format!("User[{:?}] was created successfully", user_id),
                );
                Ok(user_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create User: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
