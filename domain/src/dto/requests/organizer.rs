use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct OrganizerCreationRequest {
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tg_account: Option<String>,
}

impl OrganizerCreationRequest {
    pub fn new(
        name: String,
        email: Option<String>,
        phone: Option<String>,
        tg_account: Option<String>,
    ) -> Self {
        Self {
            name,
            email,
            phone,
            tg_account,
        }
    }
}
