use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref NAME_REGEX: Regex =
        Regex::new(r"^([a-zA-Z .\-_0-9]){4,32}$").expect("failed to compile name regex");
}

pub fn is_valid_name(name: &str) -> bool {
    NAME_REGEX.is_match(name)
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_valid_names() {
        assert!(is_valid_name("username"));
        assert!(is_valid_name("Michael"));
        assert!(is_valid_name("john_doe"));
        assert!(is_valid_name("user.name"));
        assert!(is_valid_name("user-name"));
        assert!(is_valid_name("12345"));
        assert!(is_valid_name("123456"));
        assert!(is_valid_name("johndoe123"));
        assert!(is_valid_name("john_doe123"));
        assert!(is_valid_name("username123"));
        assert!(is_valid_name("user"));
        assert!(is_valid_name("1234"));
        assert!(is_valid_name("tyrique107"));
        assert!(is_valid_name("thischaractersusernamethatpassye"));
    }

    #[test]
    fn test_invalid_names() {
        assert!(!is_valid_name(""));
        assert!(!is_valid_name("123"));
        assert!(!is_valid_name("abc"));
        assert!(!is_valid_name("!#$%&'*+-/=?^_`{|}~"));
        assert!(!is_valid_name("user\nname"));
        assert!(!is_valid_name("thischaractersusernamethatpassnot"));
    }
}
