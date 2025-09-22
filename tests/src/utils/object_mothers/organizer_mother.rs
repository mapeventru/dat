use crate::utils::generators::FakeEntity;
use domain::{
    dto::{
        commands::organizer::OrganizerCreationData, requests::organizer::OrganizerCreationRequest,
    },
    entities::{
        identifiers::{Identifier, OrganizerID},
        organizer::Organizer,
    },
};

use std::marker::PhantomData;

pub struct OrganizerMother<ID: Identifier> {
    id: PhantomData<ID>,
}

impl<ID: Identifier> OrganizerMother<ID> {
    pub fn random_example(id: ID) -> Organizer<ID> {
        Organizer::generate(id)
    }
    pub fn creation_request(id: ID) -> OrganizerCreationRequest {
        OrganizerCreationRequest::new(
            format!("ABCinc {:#?}", id),
            Some("abc@efg.com".to_owned()),
            Some("+7 123-456-7890".to_owned()),
            Some("@12345".to_owned()),
        )
    }
    pub fn creation_data(id: ID) -> OrganizerCreationData {
        let request = Self::creation_request(id);
        OrganizerCreationData::from_request(request).unwrap()
    }
    pub fn entity(id: ID) -> Organizer<ID> {
        let creation_data = Self::creation_data(id.clone());
        Organizer::new(
            OrganizerID::new(id),
            creation_data.name,
            creation_data.email,
            creation_data.phone,
            creation_data.tg_account,
        )
    }
}
