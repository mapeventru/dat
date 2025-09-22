use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::identifiers::{Identifier, SubscriptionID},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::subscription_repository::SubscriptionRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct RemoveSubscriptionUseCase<
    'a,
    'b,
    ID: Identifier,
    R: SubscriptionRepository<ID>,
    L: Logger,
> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    RemoveSubscriptionUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        RemoveSubscriptionUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    AbstractUseCase<SubscriptionID<ID>, SubscriptionID<ID>>
    for RemoveSubscriptionUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        subscription_id: SubscriptionID<ID>,
    ) -> Result<SubscriptionID<ID>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Subscription[{:?}] removal request", subscription_id),
        );
        let removal_result = self.repository.delete(subscription_id.clone()).await;
        match removal_result {
            Ok(id) => {
                self.logger.info(
                    request_id,
                    &format!("Subscription[{:?}] has been removed", id),
                );
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!(
                    "Failed to remove Subscription[{:?}]: {}",
                    subscription_id, e
                );
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
