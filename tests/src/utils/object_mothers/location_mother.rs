use crate::utils::generators::FakeEntity;
use domain::{
    dto::{commands::location::LocationCreationData, requests::location::LocationCreationRequest},
    entities::{
        identifiers::{Identifier, LocationID},
        location::Location,
    },
};

use std::marker::PhantomData;

pub struct LocationMother<ID: Identifier> {
    id: PhantomData<ID>,
}

impl<ID: Identifier> LocationMother<ID> {
    pub fn random_example(id: ID) -> Location<ID> {
        Location::generate(id)
    }
    pub fn creation_request(id: ID) -> LocationCreationRequest {
        let address = format!("England, London, Rotherhithe St {:#?}", id);
        LocationCreationRequest::new(address, "45.0".to_owned(), "60.0".to_owned())
    }
    pub fn creation_data(id: ID) -> LocationCreationData {
        let request = Self::creation_request(id);
        LocationCreationData::from_request(request).unwrap()
    }
    pub fn location(id: ID) -> Location<ID> {
        let creation_data = Self::creation_data(id.clone());
        Location::new(
            LocationID::new(id),
            creation_data.address,
            creation_data.coordinates,
        )
    }
}
