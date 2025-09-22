use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::{Identifier, OrganizerID};
use domain::entities::organizer::Organizer;
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::organizer_repository::OrganizerRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct FindOrganizerUseCase<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger>
    FindOrganizerUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        FindOrganizerUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger>
    AbstractUseCase<OrganizerID<ID>, Option<Organizer<ID>>>
    for FindOrganizerUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        organizer_id: OrganizerID<ID>,
    ) -> Result<Option<Organizer<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Organizer[{:?}] find request", organizer_id),
        );
        let find_result = self.repository.find_by_id(organizer_id.clone()).await;
        match find_result {
            Ok(found) => {
                if found.is_some() {
                    self.logger.info(
                        request_id,
                        &format!("Organizer[{:?}] has been found", organizer_id),
                    );
                } else {
                    self.logger.info(
                        request_id,
                        &format!("Organizer[{:?}] hasn't been found", organizer_id),
                    );
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Organizer[{:?}]: {}", organizer_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
