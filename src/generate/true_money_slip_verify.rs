use crate::generate::require;
use crate::tlv::{encode, tag, with_crc_tag};
use crate::Result;

#[derive(Debug, Clone)]
pub struct TrueMoneySlipVerifyConfig {
    /// Event Type (Example: P2P)
    pub event_type: String,
    /// Transaction ID
    pub transaction_id: String,
    /// Date (DDMMYYYY)
    pub date: String,
}

/// Generate TrueMoney Slip Verify QR Code
///
/// Same as a regular Slip Verify QR but with some differences
/// - Tag 00 and 01 are set to '01'
/// - Tag 51 does not exist
/// - Additional tags that are TrueMoney-specific
/// - CRC checksum are case-sensitive
pub fn true_money_slip_verify(config: TrueMoneySlipVerifyConfig) -> Result<String> {
    require(&config.event_type, "event_type")?;
    require(&config.transaction_id, "transaction_id")?;
    require(&config.date, "date")?;

    let tag00_data = vec![
        tag("00", "01"),
        tag("01", "01"),
        tag("02", &config.event_type),
        tag("03", &config.transaction_id),
        tag("04", &config.date),
    ];

    let payload = vec![tag("00", &encode(&tag00_data)?)];

    with_crc_tag(&encode(&payload)?, "91", false) // Note: case-sensitive (false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PromptParseError;

    fn config(event_type: &str, transaction_id: &str, date: &str) -> TrueMoneySlipVerifyConfig {
        TrueMoneySlipVerifyConfig {
            event_type: event_type.to_string(),
            transaction_id: transaction_id.to_string(),
            date: date.to_string(),
        }
    }

    #[test]
    fn test_true_money_slip_verify_matches_upstream() {
        let result = true_money_slip_verify(config("P2P", "TXN123456789", "01012024")).unwrap();
        assert_eq!(
            result,
            "00470002010102010203P2P0312TXN1234567890408010120249104430c"
        );
    }

    #[test]
    fn test_true_money_slip_verify_rejects_invalid_input() {
        let cases = [
            (config("", "TXN123456789", "01012024"), "event_type"),
            (config("P2P", "", "01012024"), "transaction_id"),
            (config("P2P", "TXN123456789", ""), "date"),
        ];
        for (config, missing) in cases {
            assert!(matches!(
                true_money_slip_verify(config),
                Err(PromptParseError::MissingRequiredField(field)) if field == missing
            ));
        }

        assert!(matches!(
            true_money_slip_verify(config("P2P", &"1".repeat(70), "01012024")),
            Err(PromptParseError::InvalidTlv)
        ));
    }
}
