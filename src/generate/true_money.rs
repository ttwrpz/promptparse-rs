use crate::error::PromptParseError;
use crate::generate::is_digits;
use crate::tlv::{encode, tag, with_crc_tag};
use crate::utils::amount;
use crate::utils::encoder::encode_tag81;
use crate::Result;

#[derive(Debug, Clone)]
pub struct TrueMoneyConfig {
    /// Mobile number
    pub mobile_no: String,
    /// Transaction amount
    pub amount: Option<f64>,
    /// Personal message (Tag 81)
    pub message: Option<String>,
}

/// Generate QR Code for TrueMoney Wallet
///
/// This QR Code can also be scanned with other apps,
/// just like a regular e-Wallet PromptPay QR
/// but `Personal Message (Tag 81)` will be ignored.
pub fn true_money(config: TrueMoneyConfig) -> Result<String> {
    let mobile_no = &config.mobile_no;
    if mobile_no.len() != 10 || !mobile_no.starts_with('0') || !is_digits(mobile_no) {
        return Err(PromptParseError::InvalidMobileNumber);
    }
    let amount = amount::format(config.amount)?;
    let message = config.message.filter(|message| !message.is_empty());

    let tag29_data = vec![
        tag("00", "A000000677010111"),
        tag("03", &format!("14000{}", config.mobile_no)),
    ];

    let mut payload = vec![
        tag("00", "01"),
        tag("01", if amount.is_none() { "11" } else { "12" }),
        tag("29", &encode(&tag29_data)?),
        tag("53", "764"),
        tag("58", "TH"),
    ];

    if let Some(amount) = &amount {
        payload.push(tag("54", amount));
    }

    if let Some(message) = message {
        payload.push(tag("81", &encode_tag81(&message)));
    }

    with_crc_tag(&encode(&payload)?, "63", true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(amount: Option<f64>, message: Option<&str>) -> TrueMoneyConfig {
        TrueMoneyConfig {
            mobile_no: "0801111111".to_string(),
            amount,
            message: message.map(str::to_string),
        }
    }

    #[test]
    fn test_true_money_optional_values_and_amount_format() {
        let minimal =
            "00020101021129390016A000000677010111031514000080111111153037645802TH63047C0F";
        assert_eq!(true_money(config(None, Some(""))).unwrap(), minimal);
        assert_eq!(true_money(config(Some(0.0), None)).unwrap(), minimal);
        assert_eq!(true_money(config(Some(-0.0), None)).unwrap(), minimal);

        assert_eq!(
            true_money(config(Some(0.005), Some("😀"))).unwrap(),
            "00020101021229390016A000000677010111031514000080111111153037645802TH54040.018108D83DDE006304314D"
        );
    }

    #[test]
    fn test_true_money_rejects_invalid_input() {
        for amount in [f64::NAN, f64::INFINITY, -0.01, 0.001, 10000000000.0] {
            assert!(
                matches!(
                    true_money(config(Some(amount), None)),
                    Err(PromptParseError::InvalidAmount)
                ),
                "{amount}"
            );
        }

        for mobile_no in [
            "",
            "080-111-1111",
            "+66801111111",
            "๐801111111",
            "0801111111 ",
            "0",
            "801111111",
            "0066801111111",
            &"0".repeat(70),
        ] {
            let config = TrueMoneyConfig {
                mobile_no: mobile_no.to_string(),
                amount: None,
                message: None,
            };
            assert!(
                matches!(
                    true_money(config),
                    Err(PromptParseError::InvalidMobileNumber)
                ),
                "{mobile_no:?}"
            );
        }

        assert_eq!(
            true_money(config(None, Some(&"x".repeat(24)))).unwrap(),
            "00020101021129390016A000000677010111031514000080111111153037645802TH81960078007800780078007800780078007800780078007800780078007800780078007800780078007800780078007800786304D2B0"
        );
        assert_eq!(
            true_money(config(None, Some(&"😀".repeat(12)))).unwrap(),
            "00020101021129390016A000000677010111031514000080111111153037645802TH8196D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE00D83DDE006304AB03"
        );
        assert!(matches!(
            true_money(config(None, Some(&"x".repeat(25)))),
            Err(PromptParseError::InvalidTlv)
        ));
        assert!(matches!(
            true_money(config(None, Some(&format!("{}x", "😀".repeat(12))))),
            Err(PromptParseError::InvalidTlv)
        ));
    }
}
