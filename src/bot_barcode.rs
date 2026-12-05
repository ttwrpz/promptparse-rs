use crate::generate::bill_payment;
use crate::generate::BillPaymentConfig;
use crate::utils::amount;
use crate::Result;
use std::fmt;

#[derive(Debug, Clone)]
pub struct BotBarcode {
    pub biller_id: String,
    pub ref1: String,
    pub ref2: Option<String>,
    pub amount: Option<f64>,
}

impl BotBarcode {
    pub fn new(biller_id: String, ref1: String, ref2: Option<String>, amount: Option<f64>) -> Self {
        Self {
            biller_id,
            ref1,
            ref2,
            amount,
        }
    }

    /// Parse barcode data string (BOT Barcode Standard)
    pub fn from_string(payload: &str) -> Option<Self> {
        let data: Vec<&str> = payload.strip_prefix('|')?.split('\r').collect();
        let [biller_id, ref1, ref2, amount] = data[..] else {
            return None;
        };

        let satang = parse_satang(amount)?;
        let amount = (satang != 0).then(|| satang as f64 / 100.0);

        Some(Self::new(
            biller_id.to_string(),
            ref1.to_string(),
            (!ref2.is_empty()).then(|| ref2.to_string()),
            amount,
        ))
    }

    /// Converts BOT Barcode to PromptPay QR Tag 30 (Bill Payment)
    ///
    /// This method works for some biller, depends on destination bank
    pub fn to_qr_tag30(&self) -> Result<String> {
        let config = BillPaymentConfig {
            biller_id: self.biller_id.clone(),
            amount: self.amount,
            ref1: self.ref1.clone(),
            ref2: self.ref2.clone(),
            ref3: None,
        };

        bill_payment(config)
    }
}

fn parse_satang(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

impl fmt::Display for BotBarcode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let satang = self
            .amount
            .filter(|&amount| amount > 0.0)
            .and_then(amount::to_fixed)
            .map(|fixed| fixed.replace('.', ""));
        let amount_str = match satang.as_deref().map(|s| s.trim_start_matches('0')) {
            Some("") | None => "0",
            Some(digits) => digits,
        };

        write!(
            f,
            "|{}\r{}\r{}\r{}",
            self.biller_id,
            self.ref1,
            self.ref2.as_deref().unwrap_or(""),
            amount_str
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Expected {
        payload: &'static str,
        ref2: Option<&'static str>,
        amount: Option<f64>,
        to_string: &'static str,
        to_qr_tag30: &'static str,
    }

    fn check(expected: Expected) {
        let barcode = BotBarcode::from_string(expected.payload).unwrap();
        assert_eq!(barcode.biller_id, "1");
        assert_eq!(barcode.ref1, "2");
        assert_eq!(barcode.ref2.as_deref(), expected.ref2);
        assert_eq!(barcode.amount, expected.amount, "{:?}", expected.payload);
        assert_eq!(barcode.to_string(), expected.to_string);
        assert_eq!(barcode.to_qr_tag30().unwrap(), expected.to_qr_tag30);
    }

    #[test]
    fn test_bot_barcode_from_string_matches_upstream() {
        let cases = [
            Expected {
                payload: "|1\r2\r3\r4",
                ref2: Some("3"),
                amount: Some(0.04),
                to_string: "|1\r2\r3\r4",
                to_qr_tag30: "00020101021230350016A00000067701011201011020120301353037645802TH54040.04630413D7",
            },
            Expected {
                payload: "|1\r2\r\r1",
                ref2: None,
                amount: Some(0.01),
                to_string: "|1\r2\r\r1",
                to_qr_tag30: "00020101021230300016A000000677010112010110201253037645802TH54040.016304BC13",
            },
            Expected {
                payload: "|1\r2\r\r5",
                ref2: None,
                amount: Some(0.05),
                to_string: "|1\r2\r\r5",
                to_qr_tag30: "00020101021230300016A000000677010112010110201253037645802TH54040.0563043515",
            },
            Expected {
                payload: "|1\r2\r\r0100",
                ref2: None,
                amount: Some(1.0),
                to_string: "|1\r2\r\r100",
                to_qr_tag30: "00020101021230300016A000000677010112010110201253037645802TH54041.0063045191",
            },
            Expected {
                payload: "|1\r2\r\r364922",
                ref2: None,
                amount: Some(3649.22),
                to_string: "|1\r2\r\r364922",
                to_qr_tag30: "00020101021230300016A000000677010112010110201253037645802TH54073649.2263045B19",
            },
            Expected {
                payload: "|1\r2\r\r999999999999",
                ref2: None,
                amount: Some(9999999999.99),
                to_string: "|1\r2\r\r999999999999",
                to_qr_tag30: "00020101021230300016A000000677010112010110201253037645802TH54139999999999.996304E7BC",
            },
            Expected {
                payload: "|1\r2\r\r115",
                ref2: None,
                amount: Some(1.15),
                to_string: "|1\r2\r\r115",
                to_qr_tag30: "00020101021230300016A000000677010112010110201253037645802TH54041.1563043766",
            },
        ];

        for expected in cases {
            check(expected);
        }
    }

    #[test]
    fn test_bot_barcode_from_string_amount_too_long_for_qr() {
        let cases = [
            (
                "|1\r2\r\r1000000000000",
                10000000000.0,
                "|1\r2\r\r1000000000000",
            ),
            (
                "|1\r2\r\r18446744073709551615",
                184467440737095520.0,
                "|1\r2\r\r18446744073709552000",
            ),
        ];

        for (payload, amount, to_string) in cases {
            let barcode = BotBarcode::from_string(payload).unwrap();
            assert_eq!(barcode.amount, Some(amount));
            assert_eq!(barcode.to_string(), to_string);
            assert!(matches!(
                barcode.to_qr_tag30(),
                Err(crate::PromptParseError::InvalidAmount)
            ));
        }
    }

    #[test]
    fn test_bot_barcode_from_string_rejects_invalid() {
        let cases = [
            "",
            "|",
            "1\r2\r\r0",
            "|1\r2\r\r",
            "|1\r2\r\r0\r9",
            "|1\r2\r\r 0x1A",
            "|1\r2\r\r5 ",
            "|1\r2\r\r-0",
            "|1\r2\r\r-5",
            "|1\r2\r\r+5",
            "|1\r2\r\r12.9",
            "|1\r2\r\r112.5",
            "|1\r2\r\r1e3",
            "|1\r2\r\r٣",
            "|1\r2\r\r18446744073709551616",
        ];

        for payload in cases {
            assert!(BotBarcode::from_string(payload).is_none(), "{payload:?}");
        }
        assert!(BotBarcode::from_string(&format!("|1\r2\r\r{}", "9".repeat(400))).is_none());
    }

    fn to_string_with_amount(amount: f64) -> String {
        BotBarcode::new("1".to_string(), "2".to_string(), None, Some(amount)).to_string()
    }

    #[test]
    fn test_bot_barcode_to_string_amounts() {
        let cases = [
            (0.625, "|1\r2\r\r63"),
            (8.345, "|1\r2\r\r835"),
            (0.0, "|1\r2\r\r0"),
            (-0.0, "|1\r2\r\r0"),
            (f64::NAN, "|1\r2\r\r0"),
            (1e-7, "|1\r2\r\r0"),
            (123456.789, "|1\r2\r\r12345679"),
            (1.125, "|1\r2\r\r113"),
            (18380823171697.26, "|1\r2\r\r1838082317169726"),
            (1e20, "|1\r2\r\r10000000000000000000000"),
            (-2.5, "|1\r2\r\r0"),
            (-0.01, "|1\r2\r\r0"),
            (f64::INFINITY, "|1\r2\r\r0"),
            (f64::NEG_INFINITY, "|1\r2\r\r0"),
            (1e21, "|1\r2\r\r0"),
            (f64::MAX, "|1\r2\r\r0"),
        ];

        for (amount, expected) in cases {
            assert_eq!(to_string_with_amount(amount), expected, "amount {amount}");
        }
    }
}
