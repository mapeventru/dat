use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref EMAIL_REGEX: Regex = Regex::new(
        // r"^((([!#$%&'*+\-/=?^_`{|}~\w])|([!#$%&'*+\-/=?^_`{|}~\w][!#$%&'*+\-/=?^_`{|}~\.\w]{0,}[!#$%&'*+\-/=?^_`{|}~\w]))[@]\w+([-.]\w+)*\.\w+([-.]\w+)*)$"
        // r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$"
        // r"[\w+-]+(?:\.[\w+-]+)*@[\w+-]+(?:\.[\w+-]+)*(?:\.[a-zA-Z]{2,4})"
        // r"^(?=[A-Z0-9][A-Z0-9@._%+-]{5,253}+$)[A-Z0-9._%+-]{1,64}+@(?:(?=[A-Z0-9-]{1,63}+\.)[A-Z0-9]++(?:-[A-Z0-9]++)*+\.){1,8}+[A-Z]{2,63}+$"
        // r"^[a-zA-Z0-9._%+-]{1,64}@(?:[a-zA-Z0-9-]{1,63}\.){1,125}[a-zA-Z]{2,63}$"
        // r"^[^@\s]*?@[^@\s]*?\.[^@\s]*$"
        r"^[a-z0-9_]+(\.[a-z0-9_]+)*@[a-z0-9_]+(\.[a-z0-9]+)+$"
    ).expect("failed to compile email regex");
}

pub fn is_valid_email(email: &str) -> bool {
    EMAIL_REGEX.is_match(&email.to_lowercase())
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_valid_emails() {
        assert!(is_valid_email("test@example.com"));
        assert!(is_valid_email("with_underline@yahoo.com"));
        assert!(is_valid_email("test.user@example.co.uk"));
        assert!(is_valid_email("long.email.address@sub.domain.example.com"));
        // assert!(is_valid_email("user+alias@example.com"));
        assert!(is_valid_email("1234567890@example.com"));
        // assert!(is_valid_email("!#$%&'*+-/=?^_`{|}~@example.com"));
        assert!(is_valid_email("firstname.lastname@example.com"));
        assert!(is_valid_email("test@subdomain.example.com"));
    }

    #[test]
    fn test_invalid_emails() {
        assert!(!is_valid_email(""));
        assert!(!is_valid_email("123"));
        assert!(!is_valid_email("abc"));
        assert!(!is_valid_email("@"));
        assert!(!is_valid_email("invalid-email"));
        assert!(!is_valid_email("invalid-email@"));
        assert!(!is_valid_email("invalid-email@."));
        assert!(!is_valid_email("@example.com"));
        assert!(!is_valid_email("test@.com"));
        assert!(!is_valid_email("test@example..com"));
        assert!(!is_valid_email("test@example"));
        assert!(!is_valid_email("test @example.com"));
        assert!(!is_valid_email("test\n@example.com"));
        assert!(!is_valid_email("test@example.com\n"));
        assert!(!is_valid_email("test@example.com "));
        assert!(!is_valid_email("test..user@example.com"));
    }
}
