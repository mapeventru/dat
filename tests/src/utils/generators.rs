use domain::entities::identifiers::Identifier;
use rand::rngs::ThreadRng;
use rand::Rng;

pub mod ad_agent_generator;
pub mod event_generator;
pub mod location_generator;
pub mod organizer_generator;
pub mod subscription_generator;
pub mod user_generator;

pub trait FakeEntity<ID: Identifier> {
    fn generate(id: ID) -> Self
    where
        Self: Sized;
}

fn generate_phone_number(rng: &mut ThreadRng) -> String {
    let part1: u32 = rng.random_range(100..999);
    let part2: u32 = rng.random_range(100..999);
    let part3: u32 = rng.random_range(1000..9999);
    format!("+7 {}-{}-{}", part1, part2, part3)
}
