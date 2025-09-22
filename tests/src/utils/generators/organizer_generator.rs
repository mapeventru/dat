use super::FakeEntity;
use domain::entities::email::Email;
use domain::entities::identifiers::{Identifier, OrganizerID};
use domain::entities::organizer::{Organizer, OrganizerName};
use domain::entities::phone::Phone;
use domain::entities::tg_account::TgAccount;
use fake::faker::internet::raw::{FreeEmail as FakeEmail, Username as FakeUsername};
use fake::{locales::EN, Fake};
use rand::Rng;

fn generate_phone_number() -> String {
    let mut rng = rand::rng();
    let part1: u32 = rng.random_range(100..999);
    let part2: u32 = rng.random_range(100..999);
    let part3: u32 = rng.random_range(1000..9999);
    format!("+7 {}-{}-{}", part1, part2, part3)
}

impl<ID: Identifier> FakeEntity<ID> for Organizer<ID> {
    fn generate(id: ID) -> Self {
        let raw_name: String = {
            let mut name: String;
            loop {
                name = FakeUsername(EN).fake();
                if name.len() >= 4 {
                    break;
                }
            }
            name
        };
        let raw_email: String = FakeEmail(EN).fake();
        let raw_phone = generate_phone_number();
        let raw_tg_username: String = {
            let mut username: String;
            loop {
                username = FakeUsername(EN).fake();
                username.retain(|c| c != '.');
                if username.len() >= 5 {
                    break;
                }
            }
            format!("@{}", username)
        };
        Self::new(
            OrganizerID::new(id),
            OrganizerName::new(&raw_name).unwrap(),
            Some(Email::new(&raw_email).unwrap()),
            Some(Phone::new(&raw_phone).unwrap()),
            Some(TgAccount::new(&raw_tg_username).unwrap()),
        )
    }
}
