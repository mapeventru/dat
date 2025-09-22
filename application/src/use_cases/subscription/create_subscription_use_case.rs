use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    dto::{
        commands::subscription::SubscriptionCreationData,
        requests::subscription::SubscriptionCreationRequest,
    },
    entities::identifiers::{Identifier, SubscriptionID},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::subscription_repository::SubscriptionRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct CreateSubscriptionUseCase<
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
    CreateSubscriptionUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateSubscriptionUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    AbstractUseCase<SubscriptionCreationRequest, SubscriptionID<ID>>
    for CreateSubscriptionUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        request: SubscriptionCreationRequest,
    ) -> Result<SubscriptionID<ID>, ApiError> {
        self.logger
            .info(request_id, "Subscription creation request");
        let subscription_creation_data = match SubscriptionCreationData::from_request(request) {
            Ok(data) => data,
            Err(mut e) => {
                e.add_message_prefix("Failed to create Subscription");
                self.logger.warn(request_id, &e.get_error_message());
                return Err(e);
            }
        };
        let creation_result = self.repository.create(subscription_creation_data).await;
        match creation_result {
            Ok(subscription_id) => {
                self.logger.info(
                    request_id,
                    &format!(
                        "Subscription[{:?}] was created successfully",
                        subscription_id
                    ),
                );
                Ok(subscription_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create Subscription: '{}'", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
