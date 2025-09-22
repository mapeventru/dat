use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::{Identifier, LocationID};
use domain::entities::location::Location;
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::location_repository::LocationRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct FindLocationUseCase<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger>
    FindLocationUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        FindLocationUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger>
    AbstractUseCase<LocationID<ID>, Option<Location<ID>>>
    for FindLocationUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        location_id: LocationID<ID>,
    ) -> Result<Option<Location<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Location[{:?}] find request", location_id),
        );
        let find_result = self.repository.find_by_id(location_id.clone()).await;
        match find_result {
            Ok(finding) => {
                if finding.is_some() {
                    self.logger.info(
                        request_id,
                        &format!("Location[{:?}] has been found", location_id),
                    );
                } else {
                    self.logger.info(
                        request_id,
                        &format!("Location[{:?}] hasn't been found", location_id),
                    );
                }
                Ok(finding)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Location[{:?}]: '{}'", location_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
