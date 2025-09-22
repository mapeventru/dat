// use crate::entities::identifiers::Identifier;
// use async_trait::async_trait;
// use std::error::Error;

pub mod ad_agent_request_repository;
pub mod category_repository;
pub mod event_repository;
pub mod location_repository;
pub mod organizer_repository;
pub mod subscription_repository;
pub mod user_repository;

// #[moq::automock]
// #[async_trait]
// pub trait BaseRepository<I, T, ID, SpecID>: Send + Sync
// where
//     I: Send + Sync,
//     T: Send + Sync,
//     ID: Identifier,
//     SpecID: From<ID> + Send + Sync,
// {
//     async fn find_by_id(&self, id: SpecID) -> Result<Option<T>, Box<dyn Error>>;
//     async fn find_all(&self) -> Result<Vec<T>, Box<dyn Error>>;
//     async fn create(&self, entity_creation_data: I) -> Result<SpecID, Box<dyn Error>>;
//     async fn update<'a>(&self, entity: &'a T) -> Result<SpecID, Box<dyn Error>>;
//     async fn delete(&self, id: SpecID) -> Result<SpecID, Box<dyn Error>>;
// }
