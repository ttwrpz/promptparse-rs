//! Transaction amounts (tag 54) shared by the generators and validators

use crate::error::PromptParseError;
use crate::Result;

/// EMVCo limit on the length of the transaction amount (tag 54)
const MAX_LENGTH: usize = 13;

/// Digits after the decimal point, as in `toFixed(2)` upstream
const FIXED_DIGITS: u32 = 2;

/// Format an amount like `Number(amount).toFixed(2)` upstream
pub(crate) fn format(amount: Option<f64>) -> Result<Option<String>> {
    let Some(amount) = amount.filter(|&amount| amount != 0.0) else {
        return Ok(None);
    };

    if amount < 0.0 {
        return Err(PromptParseError::InvalidAmount);
    }

    to_fixed(amount)
        .filter(|formatted| formatted.len() <= MAX_LENGTH && formatted != "0.00")
        .map(Some)
        .ok_or(PromptParseError::InvalidAmount)
}

/// Parse a transaction amount (tag 54)
pub(crate) fn parse(value: &str) -> Option<f64> {
    let valid = value.len() <= MAX_LENGTH
        && value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && value.bytes().any(|b| b.is_ascii_digit())
        && value.bytes().filter(|&b| b == b'.').count() <= 1;

    if !valid {
        return None;
    }

    value.parse().ok()
}

/// Mirror `Number.prototype.toFixed(2)`
pub(crate) fn to_fixed(value: f64) -> Option<String> {
    if !(0.0..1e21).contains(&value) {
        return None;
    }

    let scale = 10u128.pow(FIXED_DIGITS);
    let (mantissa, exponent) = decompose(value);
    let scaled = if exponent >= 0 {
        (mantissa << exponent) * scale
    } else {
        let shift = exponent.unsigned_abs();
        if shift > 64 {
            0
        } else {
            (mantissa * scale + (1 << (shift - 1))) >> shift
        }
    };

    Some(format!(
        "{}.{:0width$}",
        scaled / scale,
        scaled % scale,
        width = FIXED_DIGITS as usize
    ))
}

/// Split a non-negative finite `f64` into `mantissa * 2^exponent`
fn decompose(value: f64) -> (u128, i32) {
    let bits = value.to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i32;
    let fraction = (bits & ((1 << 52) - 1)) as u128;
    if biased == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), biased - 1075)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_fixed() {
        let cases: &[(f64, &str)] = &[
            (0.0, "0.00"),
            (0.125, "0.13"),
            (0.375, "0.38"),
            (1.005, "1.00"),
            (1.125, "1.13"),
            (2.5, "2.50"),
            (0.625, "0.63"),
            (8.345, "8.35"),
            (0.005, "0.01"),
            (0.015, "0.01"),
            (0.045, "0.04"),
            (1e-7, "0.00"),
            (5e-324, "0.00"),
            (123.456, "123.46"),
            (30.0, "30.00"),
            (100.5, "100.50"),
            (10.05, "10.05"),
            (3649.22, "3649.22"),
            (0.995, "0.99"),
            (1.255, "1.25"),
            (1234.5678, "1234.57"),
            (4503599627370495.5, "4503599627370495.50"),
            (999999999999999.9, "999999999999999.88"),
            (184467440737095520.0, "184467440737095520.00"),
            (1e20, "100000000000000000000.00"),
            (9.999999999999999e20, "999999999999999868928.00"),
        ];
        for &(input, expected) in cases {
            assert_eq!(
                to_fixed(input).as_deref(),
                Some(expected),
                "toFixed({input})"
            );
        }
    }

    #[test]
    fn test_to_fixed_outside_plain_digits() {
        let cases = [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.001,
            1e21,
            f64::MAX,
        ];
        for input in cases {
            assert_eq!(to_fixed(input), None, "toFixed({input})");
        }
    }

    #[test]
    fn test_format_valid() {
        assert_eq!(format(None).unwrap(), None);
        assert_eq!(format(Some(0.0)).unwrap(), None);
        assert_eq!(format(Some(-0.0)).unwrap(), None);

        let cases: &[(f64, &str)] = &[
            (30.0, "30.00"),
            (0.125, "0.13"),
            (2.675, "2.67"),
            (0.005, "0.01"),
            (9999999999.99, "9999999999.99"),
            (9999999999.994, "9999999999.99"),
        ];
        for &(input, expected) in cases {
            assert_eq!(format(Some(input)).unwrap().as_deref(), Some(expected));
        }
    }

    #[test]
    fn test_format_rejects_invalid() {
        let cases = [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.001,
            -1.0,
            1e-7,
            0.001,
            0.0049,
            5e-324,
            9999999999.995,
            10000000000.0,
            1e13,
            1e21,
            f64::MAX,
        ];
        for input in cases {
            assert!(
                matches!(format(Some(input)), Err(PromptParseError::InvalidAmount)),
                "{input}"
            );
        }
    }

    #[test]
    fn test_parse_valid() {
        let cases: &[(&str, f64)] = &[
            ("30.00", 30.0),
            ("20.15", 20.15),
            ("100.50", 100.5),
            ("0", 0.0),
            ("0.00", 0.0),
            (".5", 0.5),
            ("5.", 5.0),
            ("00012.50", 12.5),
            ("1234567890.12", 1234567890.12),
            ("1234567890123", 1234567890123.0),
        ];
        for &(input, expected) in cases {
            assert_eq!(parse(input), Some(expected), "{input:?}");
        }
    }

    #[test]
    fn test_parse_rejects_invalid() {
        let cases = [
            "",
            ".",
            "1..2",
            "1.2.3",
            "-1",
            "+1",
            "-0",
            "1e3",
            " 1",
            "1 ",
            "12abc",
            "abc",
            "0x10",
            "Infinity",
            "NaN",
            "١٢",
            "12345678901.12",
            "12345678901234",
        ];
        for input in cases {
            assert_eq!(parse(input), None, "{input:?}");
        }
    }
}
