use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::identifiers::{CategoryID, Identifier},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::category_repository::CategoryRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct GetAllCategoriesUseCase<'a, 'b, ID: Identifier, RE: CategoryRepository<ID>, L: Logger> {
    category_repository: &'a RE,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, RE: CategoryRepository<ID>, L: Logger>
    GetAllCategoriesUseCase<'a, 'b, ID, RE, L>
{
    pub fn new(category_repository: &'a RE, logger: &'b L) -> Self {
        GetAllCategoriesUseCase {
            category_repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, RE: CategoryRepository<ID>, L: Logger>
    AbstractUseCase<(), Vec<(CategoryID<ID>, String)>>
    for GetAllCategoriesUseCase<'a, 'b, ID, RE, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        _: (),
    ) -> Result<Vec<(CategoryID<ID>, String)>, ApiError> {
        self.logger
            .info(request_id, &format!("Get all categories request"));
        let result_categories = self.category_repository.get_all_categories().await;
        match result_categories {
            Ok(categories) => {
                self.logger.info(
                    request_id,
                    &format!("Successfully got all the categories: {:?}", categories),
                );
                Ok(categories)
            }
            Err(e) => {
                let err_msg = format!("Failed to get all the categories: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
