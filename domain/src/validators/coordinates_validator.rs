pub fn are_coordinates_valid(latitude: f64, longitude: f64) -> bool {
    if f64::abs(latitude) > 90.0 {
        return false;
    }
    if f64::abs(longitude) > 180.0 {
        return false;
    }

    true
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_valid_coordinates() {
        assert_eq!(are_coordinates_valid(0.0, 0.0), true);
        assert_eq!(are_coordinates_valid(1.0, 1.0), true);
        assert_eq!(are_coordinates_valid(0.1, 0.1), true);
        assert_eq!(are_coordinates_valid(0.1, -0.1), true);
        assert_eq!(are_coordinates_valid(-0.1, 0.1), true);
        assert_eq!(are_coordinates_valid(-0.1, -0.1), true);
        assert_eq!(are_coordinates_valid(0.0, -180.0), true);
        assert_eq!(are_coordinates_valid(0.0, 180.0), true);
        assert_eq!(are_coordinates_valid(-90.0, 0.0), true);
        assert_eq!(are_coordinates_valid(90.0, 0.0), true);
        assert_eq!(are_coordinates_valid(90.0, 90.0), true);
        assert_eq!(are_coordinates_valid(90.0, 180.0), true);
        assert_eq!(are_coordinates_valid(90.0, -180.0), true);
        assert_eq!(are_coordinates_valid(-90.0, 180.0), true);
        assert_eq!(are_coordinates_valid(-90.0, -180.0), true);
    }

    #[test]
    fn test_invalid_coordinates() {
        assert_eq!(are_coordinates_valid(0.0, -180.1), false);
        assert_eq!(are_coordinates_valid(0.0, 180.1), false);
        assert_eq!(are_coordinates_valid(-90.1, 0.0), false);
        assert_eq!(are_coordinates_valid(90.1, 0.0), false);
        assert_eq!(are_coordinates_valid(90.1, 90.0), false);
        assert_eq!(are_coordinates_valid(90.1, 180.0), false);
        assert_eq!(are_coordinates_valid(90.1, -180.0), false);
        assert_eq!(are_coordinates_valid(-90.1, 180.0), false);
        assert_eq!(are_coordinates_valid(-90.1, -180.0), false);
        assert_eq!(are_coordinates_valid(90.0, 180.1), false);
        assert_eq!(are_coordinates_valid(90.0, -180.1), false);
        assert_eq!(are_coordinates_valid(-90.0, 180.1), false);
        assert_eq!(are_coordinates_valid(-90.0, -180.1), false);
        assert_eq!(are_coordinates_valid(90.1, 180.1), false);
        assert_eq!(are_coordinates_valid(90.1, -180.1), false);
        assert_eq!(are_coordinates_valid(-90.1, 180.1), false);
        assert_eq!(are_coordinates_valid(-90.1, -180.1), false);
        assert_eq!(are_coordinates_valid(0.0, 12345.6), false);
        assert_eq!(are_coordinates_valid(12345.6, 0.0), false);
        assert_eq!(are_coordinates_valid(0.0, -12345.6), false);
        assert_eq!(are_coordinates_valid(-12345.6, 0.0), false);
        assert_eq!(are_coordinates_valid(12345.6, 12345.6), false);
        assert_eq!(are_coordinates_valid(-12345.6, 12345.6), false);
        assert_eq!(are_coordinates_valid(12345.6, -12345.6), false);
        assert_eq!(are_coordinates_valid(-12345.6, -12345.6), false);
    }
}
