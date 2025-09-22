use super::FakeEntity;
use domain::entities::coordinates::{Coordinates, Latitude, Longitude};
use domain::entities::identifiers::{Identifier, LocationID};
use domain::entities::location::Location;
use fake::{faker::lorem::raw::Words as FakeWords, locales::EN, Fake};
use rand::Rng;

impl<ID: Identifier> FakeEntity<ID> for Location<ID> {
    fn generate(id: ID) -> Self {
        let mut rng = rand::rng();
        let address_words: Vec<String> = FakeWords(EN, 1..5).fake();
        let address = address_words.join(", ");
        let coordinates = (
            rng.random_range(0..90) as f64,
            rng.random_range(0..180) as f64,
        );
        Self::new(
            LocationID::new(id),
            address,
            Coordinates::new(
                Latitude::new(coordinates.0).unwrap(),
                Longitude::new(coordinates.1).unwrap(),
            ),
        )
    }
}
