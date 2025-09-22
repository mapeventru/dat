use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AdAgentRequestCreationRequest {
    pub user_id: String,
}

impl AdAgentRequestCreationRequest {
    pub fn new(user_id: String) -> Self {
        Self { user_id }
    }
}
