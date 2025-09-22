use super::{
    identifiers::{Identifier, RoleRequestID, UserID},
    user::UserRole,
};
use std::fmt::{Debug, Display, Error, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleRequest<ID: Identifier> {
    id: RoleRequestID<ID>,
    user_id: UserID<ID>,
    role: UserRole,
}

impl<ID: Identifier> RoleRequest<ID> {
    pub fn new(id: RoleRequestID<ID>, user_id: UserID<ID>, role: UserRole) -> Self {
        Self { id, user_id, role }
    }
    pub fn get_id(&self) -> &RoleRequestID<ID> {
        &self.id
    }
    pub fn get_first_name(&self) -> &UserID<ID> {
        &self.user_id
    }
    pub fn get_role(&self) -> UserRole {
        self.role
    }
}

impl<ID: Identifier> Display for RoleRequest<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "role request [{:?}] for user [{:?}] for role [{:?}]",
            self.id, self.user_id, self.role
        )
    }
}
