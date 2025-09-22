use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref PHONE_REGEX: Regex =
        Regex::new(r"^\+7\s\d{3}-\d{3}-\d{4}$").expect("Failed to compile phone regex");
}

pub fn is_valid_phone_number(phone_number: &str) -> bool {
    PHONE_REGEX.is_match(phone_number)
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_valid_phone_numbers() {
        assert_eq!(is_valid_phone_number("+7 123-456-7890"), true);
    }

    #[test]
    fn test_invalid_phone_numbers() {
        assert_eq!(is_valid_phone_number("123-456-7890"), false);
        assert_eq!(is_valid_phone_number("+1 123-456-7890"), false);
        assert_eq!(is_valid_phone_number("+7(123)456-7890"), false);
        assert_eq!(is_valid_phone_number("1234567890"), false);
        assert_eq!(is_valid_phone_number("+447700900000"), false);
        assert_eq!(is_valid_phone_number("+7123-456-7890"), false);
        assert_eq!(is_valid_phone_number("+7 1234567890"), false);
        assert_eq!(is_valid_phone_number("+7 123-456-789"), false);
        assert_eq!(is_valid_phone_number("+7  123-456-7890"), false);
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(is_valid_phone_number(""), false);
    }
}
