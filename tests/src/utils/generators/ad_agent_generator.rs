use super::FakeEntity;
use chrono::{Duration, Utc};
use domain::entities::ad_agent_request::AdAgentRequest;
use domain::entities::identifiers::{AdAgentRequestID, Identifier, UserID};
use rand::Rng;

const SECONDS_IN_DAY: f64 = 86400.0;

impl<ID: Identifier> FakeEntity<ID> for AdAgentRequest<ID> {
    fn generate(id: ID) -> Self {
        let mut rng = rand::rng();
        let raw_user_id = ID::random(&mut rng);
        let id = AdAgentRequestID::new(id);
        let user_id = UserID::new(raw_user_id);
        let time_past = rng.random_range(0.0..SECONDS_IN_DAY * 30.0);
        let created_at = Utc::now() - Duration::seconds(time_past as i64);
        Self::new(id, user_id, created_at)
    }
}
