use crate::bot_barcode::BotBarcode;
use crate::error::PromptParseError;
use crate::generate::require;
use crate::utils::amount;
use crate::Result;

#[derive(Debug, Clone)]
pub struct BotBarcodeConfig {
    /// Biller ID (Tax ID + Suffix)
    pub biller_id: String,
    /// Reference No. 1 / Customer No.
    pub ref1: String,
    /// Reference No. 2
    pub ref2: Option<String>,
    /// Transaction amount
    pub amount: Option<f64>,
}

/// Generate BOT Barcode
pub fn bot_barcode(config: BotBarcodeConfig) -> Result<String> {
    require(&config.biller_id, "biller_id")?;
    require(&config.ref1, "ref1")?;
    let ref2 = config.ref2.as_deref().unwrap_or_default();
    for field in [config.biller_id.as_str(), config.ref1.as_str(), ref2] {
        if field.contains('\r') {
            return Err(PromptParseError::InvalidBarcode);
        }
    }
    amount::format(config.amount)?;

    let barcode = BotBarcode::new(config.biller_id, config.ref1, config.ref2, config.amount);
    Ok(barcode.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(biller_id: &str, ref1: &str, amount: Option<f64>) -> BotBarcodeConfig {
        BotBarcodeConfig {
            biller_id: biller_id.to_string(),
            ref1: ref1.to_string(),
            ref2: None,
            amount,
        }
    }

    #[test]
    fn test_bot_barcode_amount_in_satang() {
        let cases = [
            (0.05, "|1\r2\r\r5"),
            (0.125, "|1\r2\r\r13"),
            (0.005, "|1\r2\r\r1"),
            (1.15, "|1\r2\r\r115"),
            (0.0, "|1\r2\r\r0"),
            (3649.22, "|1\r2\r\r364922"),
            (9999999999.99, "|1\r2\r\r999999999999"),
        ];
        for (amount, expected) in cases {
            assert_eq!(
                bot_barcode(config("1", "2", Some(amount))).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn test_bot_barcode_rejects_invalid_input() {
        for amount in [f64::NAN, f64::INFINITY, -1.0, 1e-7, 0.004, 10000000000.0] {
            assert!(
                matches!(
                    bot_barcode(config("1", "2", Some(amount))),
                    Err(PromptParseError::InvalidAmount)
                ),
                "{amount}"
            );
        }

        assert!(matches!(
            bot_barcode(config("", "2", None)),
            Err(PromptParseError::MissingRequiredField(field)) if field == "biller_id"
        ));
        assert!(matches!(
            bot_barcode(config("1", "", None)),
            Err(PromptParseError::MissingRequiredField(field)) if field == "ref1"
        ));

        let cases = [
            ("1\r", "2", None),
            ("\r", "2", None),
            ("1", "2\r3", None),
            ("1", "\r", None),
            ("1", "2", Some("3\r")),
            ("1", "2", Some("\r")),
        ];
        for (biller_id, ref1, ref2) in cases {
            let mut config = config(biller_id, ref1, None);
            config.ref2 = ref2.map(str::to_string);
            assert!(
                matches!(bot_barcode(config), Err(PromptParseError::InvalidBarcode)),
                "{biller_id:?} {ref1:?} {ref2:?}"
            );
        }
    }
}
