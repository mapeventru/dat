use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::dto::commands::ad_agent_request::AdAgentRequestCreationData;
use domain::dto::requests::ad_agent_request::AdAgentRequestCreationRequest;
use domain::entities::identifiers::{AdAgentRequestID, Identifier};
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::ad_agent_request_repository::AdAgentRequestRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct CreateAdAgentRequestUseCase<
    'a,
    'b,
    ID: Identifier,
    R: AdAgentRequestRepository<ID>,
    L: Logger,
> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: AdAgentRequestRepository<ID>, L: Logger>
    CreateAdAgentRequestUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateAdAgentRequestUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: AdAgentRequestRepository<ID>, L: Logger>
    AbstractUseCase<AdAgentRequestCreationRequest, AdAgentRequestID<ID>>
    for CreateAdAgentRequestUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        request: AdAgentRequestCreationRequest,
    ) -> Result<AdAgentRequestID<ID>, ApiError> {
        self.logger.info(
            request_id,
            &format!("AdAgentRequest creation request: {:#?}", request),
        );
        let ad_agent_request_creation_data = match AdAgentRequestCreationData::from_request(request)
        {
            Ok(data) => data,
            Err(mut e) => {
                e.add_message_prefix("Failed to create AdAgentRequest");
                self.logger.warn(request_id, &e.get_error_message());
                return Err(e);
            }
        };
        let creation_result = self.repository.create(ad_agent_request_creation_data).await;
        match creation_result {
            Ok(ad_agent_request_id) => {
                self.logger.info(
                    request_id,
                    &format!(
                        "AdAgentRequest[{:?}] was created successfully",
                        ad_agent_request_id
                    ),
                );
                Ok(ad_agent_request_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create AdAgentRequest: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
