use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::entities::{
    identifiers::{Identifier, UserID},
    user::User,
};
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::user_repository::UserRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct EditUserUseCase<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> EditUserUseCase<'a, 'b, ID, R, L> {
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        EditUserUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> AbstractUseCase<User<ID>, UserID<ID>>
    for EditUserUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        updated_user: User<ID>,
    ) -> Result<UserID<ID>, ApiError> {
        self.logger.info(
            request_id,
            &format!("User[{:?}] edit request", updated_user.get_id()),
        );
        let edit_result = self.repository.update(&updated_user).await;
        match edit_result {
            Ok(user_id) => {
                self.logger.info(
                    request_id,
                    &format!("User[{:?}] edited successfully", user_id),
                );
                Ok(user_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to edit user[{:?}]: {}", updated_user.get_id(), e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
