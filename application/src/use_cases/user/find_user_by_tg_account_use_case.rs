use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::Identifier;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::User;
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::user_repository::UserRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct FindUserByTgAccountUseCase<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger>
    FindUserByTgAccountUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        FindUserByTgAccountUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger>
    AbstractUseCase<TgAccount, Option<User<ID>>> for FindUserByTgAccountUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        user_tg_account: TgAccount,
    ) -> Result<Option<User<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("User[{:?}] find by tg_account request", user_tg_account),
        );
        let find_result = self.repository.find_by_tg_account(&user_tg_account).await;
        match find_result {
            Ok(found) => {
                if found.is_some() {
                    self.logger.info(
                        request_id,
                        &format!("User[{:?}] has been found", user_tg_account),
                    );
                } else {
                    self.logger.info(
                        request_id,
                        &format!("User[{:?}] hasn't been found", user_tg_account),
                    );
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find User[{:?}]: {}", user_tg_account, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
