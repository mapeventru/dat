use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::{Identifier, OrganizerID};
use domain::{
    dto::{
        commands::organizer::OrganizerCreationData, requests::organizer::OrganizerCreationRequest,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::organizer_repository::OrganizerRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct CreateOrganizerUseCase<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger>
    CreateOrganizerUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateOrganizerUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger>
    AbstractUseCase<OrganizerCreationRequest, OrganizerID<ID>>
    for CreateOrganizerUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        request: OrganizerCreationRequest,
    ) -> Result<OrganizerID<ID>, ApiError> {
        self.logger.info(request_id, "Organizer create request");
        let organizer_creation_data = match OrganizerCreationData::from_request(request) {
            Ok(data) => data,
            Err(mut e) => {
                e.add_message_prefix("Failed to create Organizer");
                self.logger.warn(request_id, &e.get_error_message());
                return Err(e);
            }
        };
        let creation_result = self.repository.create(organizer_creation_data).await;
        match creation_result {
            Ok(organizer_id) => {
                self.logger.info(
                    request_id,
                    &format!("Organizer[{:?}] was created successfully", organizer_id),
                );
                Ok(organizer_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create Organizer: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
