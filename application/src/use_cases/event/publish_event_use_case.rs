use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::identifiers::{EventID, Identifier},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct PublishEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> PublishEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        PublishEventUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<EventID<ID>, EventID<ID>>
    for PublishEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        event_id: EventID<ID>,
    ) -> Result<EventID<ID>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Event[{:?}] publication request", event_id),
        );
        let publication_result = self.repository.publish_event(event_id.clone()).await;
        match publication_result {
            Ok(id) => {
                self.logger
                    .info(request_id, &format!("Event[{:?}] has been published", id));
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!("Failed to publish Event[{:?}]: {}", event_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
