use super::coordinates::Coordinates;
use super::identifiers::{Identifier, LocationID};
use serde::ser::SerializeStruct;
use serde::Serialize;
use std::fmt::{Debug, Display, Error, Formatter};

#[derive(Clone, PartialEq, Debug)]
pub struct Location<ID: Identifier> {
    id: LocationID<ID>,
    address: String,
    coordinates: Coordinates,
}

impl<ID: Identifier> Location<ID> {
    pub fn new(id: LocationID<ID>, address: String, coordinates: Coordinates) -> Self {
        Self {
            id,
            address,
            coordinates,
        }
    }
    pub fn get_id(&self) -> &LocationID<ID> {
        &self.id
    }
    pub fn get_address(&self) -> &str {
        &self.address
    }
    pub fn get_coordinates(&self) -> &Coordinates {
        &self.coordinates
    }
}

impl<ID: Identifier> Display for Location<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "location [{:?}] {} has coordinates: {:?}",
            self.id, self.address, self.coordinates
        )
    }
}

impl<ID: Identifier> Serialize for Location<ID> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("Location", 4)?;
        state.serialize_field("id", &self.id)?;
        state.serialize_field("address", &self.address)?;
        state.serialize_field("latitude", &self.coordinates.get_latitude())?;
        state.serialize_field("longitude", &self.coordinates.get_longitude())?;
        state.end()
    }
}
