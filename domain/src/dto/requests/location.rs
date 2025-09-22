use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct LocationCreationRequest {
    pub address: String,
    pub latitude: String,
    pub longitude: String,
}

impl LocationCreationRequest {
    pub fn new(address: String, latitude: String, longitude: String) -> Self {
        Self {
            address,
            latitude,
            longitude,
        }
    }
}
