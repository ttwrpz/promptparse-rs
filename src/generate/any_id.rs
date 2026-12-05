use crate::error::PromptParseError;
use crate::generate::is_digits;
use crate::tlv::{encode, tag, with_crc_tag};
use crate::utils::amount;
use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyType {
    /// Mobile number
    Msisdn,
    /// National ID or Tax ID
    NatId,
    /// E-Wallet ID
    EWalletId,
    /// Bank Account (Reserved)
    BankAcc,
}

impl ProxyType {
    pub(crate) fn to_code(self) -> &'static str {
        match self {
            ProxyType::Msisdn => "01",
            ProxyType::NatId => "02",
            ProxyType::EWalletId => "03",
            ProxyType::BankAcc => "04",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AnyIdConfig {
    /// Proxy type
    pub proxy_type: ProxyType,
    /// Recipient number
    pub target: String,
    /// Transaction amount
    pub amount: Option<f64>,
}

/// Generate PromptPay AnyID (Tag 29) QR Code
pub fn any_id(config: AnyIdConfig) -> Result<String> {
    let target = match config.proxy_type {
        ProxyType::Msisdn => msisdn_target(&config.target)?,
        proxy_type if is_valid_target(proxy_type, &config.target) => config.target,
        _ => return Err(PromptParseError::InvalidTarget),
    };
    let amount = amount::format(config.amount)?;

    let tag29_data = vec![
        tag("00", "A000000677010111"),
        tag(config.proxy_type.to_code(), &target),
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

    with_crc_tag(&encode(&payload)?, "63", true)
}

/// Replace a leading `0` with `66` and left pad with `0` to 13 digits
fn msisdn_target(target: &str) -> Result<String> {
    if !is_digits(target) {
        return Err(PromptParseError::InvalidMobileNumber);
    }

    let international = match (target.len(), target.strip_prefix('0')) {
        (10, Some(rest)) => format!("66{rest}"),
        (11, None) if target.starts_with("66") => target.to_string(),
        _ => return Err(PromptParseError::InvalidMobileNumber),
    };

    Ok(format!("{international:0>13}"))
}

fn is_valid_target(proxy_type: ProxyType, target: &str) -> bool {
    let length_ok = match proxy_type {
        ProxyType::Msisdn => false,
        ProxyType::NatId => target.len() == 13,
        ProxyType::EWalletId => target.len() == 15,
        ProxyType::BankAcc => true,
    };
    length_ok && is_digits(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate(proxy_type: ProxyType, target: &str, amount: Option<f64>) -> String {
        any_id(AnyIdConfig {
            proxy_type,
            target: target.to_string(),
            amount,
        })
        .unwrap()
    }

    fn generate_err(proxy_type: ProxyType, target: &str, amount: Option<f64>) -> PromptParseError {
        any_id(AnyIdConfig {
            proxy_type,
            target: target.to_string(),
            amount,
        })
        .unwrap_err()
    }

    #[test]
    fn test_any_id_msisdn_rejects_invalid_target() {
        for target in [
            "0",
            "081222333",
            "081222333344",
            "1812223333",
            "12345678901",
            "6681222333344",
            "08122233334444",
            "",
            "081-222-3333",
            "+66812223333",
            " 0812223333",
            "081222333a",
            "๐812223333",
            "😀123456789012",
        ] {
            assert!(
                matches!(
                    generate_err(ProxyType::Msisdn, target, None),
                    PromptParseError::InvalidMobileNumber
                ),
                "{target:?}"
            );
        }
    }

    #[test]
    fn test_any_id_rejects_invalid_target() {
        let cases = [
            (ProxyType::NatId, "12345678901234"),
            (ProxyType::NatId, "๑234567890123"),
            (ProxyType::EWalletId, ""),
            (ProxyType::EWalletId, "12345678901234"),
            (ProxyType::EWalletId, "1234567890123456"),
            (ProxyType::EWalletId, "12345678901234a"),
            (ProxyType::BankAcc, " 1"),
            (ProxyType::BankAcc, "๑"),
        ];
        for (proxy_type, target) in cases {
            let err = generate_err(proxy_type, target, None);
            assert!(
                matches!(err, PromptParseError::InvalidTarget),
                "{proxy_type:?} {target:?}"
            );
            assert_eq!(err.to_string(), "Invalid target format");
        }
    }

    #[test]
    fn test_any_id_target_up_to_tlv_limit() {
        assert_eq!(
            generate(ProxyType::BankAcc, &"1".repeat(75), None),
            "00020101021129990016A000000677010111047511111111111111111111111111111111111111111111111111111111111111111111111111153037645802TH6304CFBF"
        );
        assert!(matches!(
            generate_err(ProxyType::BankAcc, &"1".repeat(76), None),
            PromptParseError::InvalidTlv
        ));
        assert!(matches!(
            generate_err(ProxyType::BankAcc, &"1".repeat(100), None),
            PromptParseError::InvalidTlv
        ));
    }

    const NAT_ID: &str = "1234567890123";

    #[test]
    fn test_any_id_rejects_invalid_amount() {
        let cases = [
            f64::INFINITY,
            f64::NEG_INFINITY,
            -1.005,
            -0.001,
            1e-7,
            5e-324,
            9999999999.995,
            1e21,
            f64::MAX,
        ];
        for amount in cases {
            assert!(
                matches!(
                    generate_err(ProxyType::NatId, NAT_ID, Some(amount)),
                    PromptParseError::InvalidAmount
                ),
                "{amount}"
            );
        }
    }
}
