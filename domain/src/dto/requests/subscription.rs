use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct SubscriptionCreationRequest {
    pub category: String,
    pub user_id: String,
    pub target_id: String,
}

impl SubscriptionCreationRequest {
    pub fn new(category: String, user_id: String, target_id: String) -> Self {
        Self {
            category,
            user_id,
            target_id,
        }
    }
}
