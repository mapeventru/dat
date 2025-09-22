use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use domain::{
    dto::{commands::event::EventCreationData, requests::event::EventCreationRequest},
    entities::identifiers::{EventID, Identifier},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};

use async_trait::async_trait;
use std::marker::PhantomData;
use uuid::Uuid;

pub struct CreateEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> CreateEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateEventUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<EventCreationRequest, EventID<ID>>
    for CreateEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        request: EventCreationRequest,
    ) -> Result<EventID<ID>, ApiError> {
        self.logger.info(request_id, "Event creation request");
        let event_creation_data = match EventCreationData::from_request(request) {
            Ok(data) => data,
            Err(mut e) => {
                e.add_message_prefix("Failed to create Event");
                self.logger.warn(request_id, &e.get_error_message());
                return Err(e);
            }
        };
        let creation_result = self.repository.create(event_creation_data).await;
        match creation_result {
            Ok(event_id) => {
                self.logger.info(
                    request_id,
                    &format!("Event[{:?}] was created successfully", event_id),
                );
                Ok(event_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create Event: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
