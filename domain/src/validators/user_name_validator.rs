use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref NAME_REGEX: Regex =
        // Regex::new(r"^([a-zA-Z]){2,32}$").expect("failed to compile name regex");
        Regex::new(r"^[\p{L}][\p{L}\s'-]+[\p{L}]$").expect("failed to compile name regex");
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("Name cannot be empty".to_string());
    }

    if name.trim().len() < 2 {
        return Err("Name is too short".to_string());
    }
    if name.len() > 128 {
        return Err("Name is too long".to_string());
    }

    if !NAME_REGEX.is_match(name) {
        return Err("Name contains invalid characters or format".to_string());
    }

    if name.contains('\n') || name.contains('\r') {
        return Err("Name contains LF and/or CR".to_string());
    }

    if name.contains("  ") || name.contains("--") || name.contains("''") {
        return Err("Name contains consecutive special characters".to_string());
    }

    if !name.chars().any(|c| c.is_alphabetic()) {
        return Err("Name must contain at least one character".to_string());
    }

    Ok(())
}

pub fn is_valid_name(name: &str) -> bool {
    check_name(name).is_ok()
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_valid_names() {
        assert!(is_valid_name("username"));
        assert!(is_valid_name("Michael"));
        assert!(is_valid_name("abc"));
        assert!(is_valid_name("user"));
        assert!(is_valid_name("Антон"));
        assert!(is_valid_name("O'Keefe"));
        assert!(is_valid_name("user-name"));
        assert!(is_valid_name("thischaractersusernamethatpassyethischaractersusernamethatpassyethischaractersusernamethatpassyethischaractersusernamethatpassye"));
    }

    #[test]
    fn test_invalid_names() {
        assert!(!is_valid_name("Bo"));
        assert!(!is_valid_name(""));
        assert!(!is_valid_name("A"));
        assert!(!is_valid_name("b"));
        assert!(!is_valid_name("123"));
        assert!(!is_valid_name("john_doe"));
        assert!(!is_valid_name("12345"));
        assert!(!is_valid_name("123456"));
        assert!(!is_valid_name("johndoe123"));
        assert!(!is_valid_name("john_doe123"));
        assert!(!is_valid_name("username123"));
        assert!(!is_valid_name("1234"));
        assert!(!is_valid_name("!#$%&'*+-/=?^_`{|}~"));
        assert!(!is_valid_name("user\nname"));
        assert!(!is_valid_name("user.name"));
        assert!(!is_valid_name("thischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpass"));
    }
}
