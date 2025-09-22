use super::identifiers::{AdAgentRequestID, Identifier, UserID};
use chrono::{DateTime, Utc};
use std::fmt::{Debug, Display, Error, Formatter};

#[derive(Clone, Debug)]
pub struct AdAgentRequest<ID: Identifier> {
    id: AdAgentRequestID<ID>,
    user_id: UserID<ID>,
    created_at: DateTime<Utc>,
}

impl<ID: Identifier> AdAgentRequest<ID> {
    pub fn new(id: AdAgentRequestID<ID>, user_id: UserID<ID>, created_at: DateTime<Utc>) -> Self {
        Self {
            id,
            user_id,
            created_at,
        }
    }
    pub fn get_id(&self) -> &AdAgentRequestID<ID> {
        &self.id
    }
    pub fn get_user_id(&self) -> &UserID<ID> {
        &self.user_id
    }
    pub fn get_created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }
}

impl<ID: Identifier> Display for AdAgentRequest<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "AdAgentRequest [{:?}] for user {:?} was created at {}",
            self.id, self.user_id, self.created_at
        )
    }
}
