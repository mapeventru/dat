use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::identifiers::{EventID, Identifier},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct WithdrawEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> WithdrawEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        WithdrawEventUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<EventID<ID>, EventID<ID>>
    for WithdrawEventUseCase<'a, 'b, ID, R, L>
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
            &format!("Event[{:?}] withdrawn request", event_id),
        );
        let withdrawal_result = self.repository.withdraw_event(event_id.clone()).await;
        match withdrawal_result {
            Ok(id) => {
                self.logger
                    .info(request_id, &format!("Event[{:?}] has been withdrawn", id));
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!("Failed to withdraw Event[{:?}]: {}", event_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
