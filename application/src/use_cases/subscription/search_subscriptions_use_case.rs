use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        identifiers::{Identifier, UserID},
        subscription::Subscription,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::subscription_repository::SubscriptionRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct SearchSubscriptionsUseCase<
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
    SearchSubscriptionsUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        SearchSubscriptionsUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    AbstractUseCase<UserID<ID>, Vec<Subscription<ID>>>
    for SearchSubscriptionsUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        user_id: UserID<ID>,
    ) -> Result<Vec<Subscription<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Subscription search request for UserID: {:?}", user_id),
        );
        let result_subscriptions = self.repository.find_by_user_id(user_id.clone()).await;
        match result_subscriptions {
            Ok(subscriptions) => {
                self.logger.info(
                    request_id,
                    &format!(
                        "Successful search of subscriptions (UserID: {:?}): {:?}",
                        user_id, subscriptions
                    ),
                );
                Ok(subscriptions)
            }
            Err(e) => {
                let err_msg = format!(
                    "Failed to search subscriptions (UserID: {:?}): {}",
                    user_id, e
                );
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
