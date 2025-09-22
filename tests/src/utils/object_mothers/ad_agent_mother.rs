use crate::utils::generators::FakeEntity;
use chrono::{DateTime, Utc};
use domain::{
    dto::{
        commands::ad_agent_request::AdAgentRequestCreationData,
        requests::ad_agent_request::AdAgentRequestCreationRequest,
    },
    entities::{
        ad_agent_request::AdAgentRequest,
        identifiers::{AdAgentRequestID, Identifier, UserID},
    },
};

use std::marker::PhantomData;

pub struct AdAgentRequestMother<ID: Identifier> {
    id: PhantomData<ID>,
}

impl<ID: Identifier> AdAgentRequestMother<ID> {
    pub fn random_example(id: ID) -> AdAgentRequest<ID> {
        AdAgentRequest::generate(id)
    }
    pub fn user_request(id: ID, user_id: ID) -> AdAgentRequest<ID> {
        AdAgentRequest::new(AdAgentRequestID::new(id), UserID::new(user_id), Utc::now())
    }
    pub fn creation_request(id: ID) -> AdAgentRequestCreationRequest {
        AdAgentRequestCreationRequest::new(format!("{:#?}", id))
    }
    pub fn creation_data(id: ID) -> AdAgentRequestCreationData<ID> {
        let request = Self::creation_request(id);
        AdAgentRequestCreationData::from_request(request).unwrap()
    }
    pub fn entity(id: ID) -> AdAgentRequest<ID> {
        let creation_data = Self::creation_data(id.clone());
        let datetime = DateTime::parse_from_rfc3339("2023-10-27T10:00:00Z").unwrap();
        AdAgentRequest::new(
            AdAgentRequestID::new(id),
            creation_data.user_id,
            datetime.into(),
        )
    }
}
