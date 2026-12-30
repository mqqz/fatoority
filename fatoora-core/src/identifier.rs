//! The formats of Saudi tax identifiers, shared by the CSR checks and the invoice
//! business rules so that the two cannot disagree.

/// Exactly `len` ASCII digits.
pub(crate) fn ascii_digits(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// A VAT registration number: 15 digits that start and end with 3 (BR-KSA-39, BR-KSA-40).
pub(crate) fn is_vat_number(value: &str) -> bool {
    ascii_digits(value, 15) && value.starts_with('3') && value.ends_with('3')
}

/// A tax identification number: 10 digits.
pub(crate) fn is_tin(value: &str) -> bool {
    ascii_digits(value, 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vat_number_is_15_digits_that_start_and_end_with_3() {
        assert!(is_vat_number("399999999900003"));
        for wrong in [
            "",
            "39999999990000",
            "3999999999000033",
            "299999999900003",
            "399999999900002",
            "3999999999 0003",
            "٣99999999900003",
        ] {
            assert!(!is_vat_number(wrong), "{wrong}");
        }
    }

    #[test]
    fn a_tin_is_10_digits() {
        assert!(is_tin("3999999999"));
        assert!(!is_tin("399999999"));
        assert!(!is_tin("39999999990"));
        assert!(!is_tin("399999999x"));
    }
}
