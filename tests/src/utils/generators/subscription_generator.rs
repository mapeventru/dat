use super::FakeEntity;
use domain::entities::identifiers::{
    CategoryID, Identifier, LocationID, OrganizerID, SubscriptionID, UserID,
};
use domain::entities::subscription::{Subscription, TargetID};
use rand::Rng;

impl<ID: Identifier> FakeEntity<ID> for Subscription<ID> {
    fn generate(id: ID) -> Self {
        let mut rng = rand::rng();
        let raw_user_id = ID::random(&mut rng);
        let user_id = UserID::new(raw_user_id);
        let raw_target_id = ID::random(&mut rng);
        let target_type_id = rng.random_range(0..=2);
        let target_id: TargetID<ID> = match target_type_id {
            0 => TargetID::EventCategory(CategoryID::new(raw_target_id)),
            1 => TargetID::EventLocation(LocationID::new(raw_target_id)),
            _ => TargetID::EventOrganizer(OrganizerID::new(raw_target_id)),
        };
        Self::new(SubscriptionID::new(id), user_id, target_id)
    }
}
