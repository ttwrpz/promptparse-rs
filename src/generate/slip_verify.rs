use crate::generate::require;
use crate::tlv::{encode, tag, with_crc_tag};
use crate::Result;

#[derive(Debug, Clone)]
pub struct SlipVerifyConfig {
    /// Bank code
    pub sending_bank: String,
    /// Transaction reference
    pub trans_ref: String,
}

/// Generate Slip Verify QR Code
///
/// This also called "Mini-QR" that embedded in slip used for verify transactions
pub fn slip_verify(config: SlipVerifyConfig) -> Result<String> {
    require(&config.sending_bank, "sending_bank")?;
    require(&config.trans_ref, "trans_ref")?;

    let tag00_data = vec![
        tag("00", "000001"),
        tag("01", &config.sending_bank),
        tag("02", &config.trans_ref),
    ];

    let payload = vec![tag("00", &encode(&tag00_data)?), tag("51", "TH")];

    with_crc_tag(&encode(&payload)?, "91", true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PromptParseError;

    fn config(sending_bank: &str, trans_ref: &str) -> SlipVerifyConfig {
        SlipVerifyConfig {
            sending_bank: sending_bank.to_string(),
            trans_ref: trans_ref.to_string(),
        }
    }

    #[test]
    fn test_slip_verify_rejects_invalid_input() {
        assert!(matches!(
            slip_verify(config("", "0002123123121200011")),
            Err(PromptParseError::MissingRequiredField(field)) if field == "sending_bank"
        ));
        assert!(matches!(
            slip_verify(config("002", "")),
            Err(PromptParseError::MissingRequiredField(field)) if field == "trans_ref"
        ));

        assert_eq!(
            slip_verify(config("014", &"A".repeat(78))).unwrap(),
            "0099000600000101030140278AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA5102TH910470B5"
        );
        assert!(matches!(
            slip_verify(config("014", &"A".repeat(79))),
            Err(PromptParseError::InvalidTlv)
        ));
    }
}
