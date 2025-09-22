use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        event::Event,
        identifiers::{EventID, Identifier},
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct FindEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    event_repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> FindEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(event_repository: &'a R, logger: &'b L) -> Self {
        FindEventUseCase {
            event_repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<EventID<ID>, Option<Event<ID>>>
    for FindEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        event_id: EventID<ID>,
    ) -> Result<Option<Event<ID>>, ApiError> {
        self.logger
            .info(request_id, &format!("Event[{:?}] find request", event_id));
        let find_result = self.event_repository.find_by_id(event_id.clone()).await;
        match find_result {
            Ok(found) => {
                if found.is_some() {
                    self.logger
                        .info(request_id, &format!("Event[{:?}] has been found", event_id));
                } else {
                    self.logger.info(
                        request_id,
                        &format!("Event[{:?}] hasn't been found", event_id),
                    );
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Event[{:?}]: {}", event_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
