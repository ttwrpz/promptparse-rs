use crate::generate::any_id::ProxyType;
use crate::parser::parse;
use crate::utils::amount;

#[derive(Debug, Clone, PartialEq)]
pub struct AnyIdData {
    /// Proxy type
    pub r#type: ProxyType,
    /// Target identifier (e.g. mobile number or National ID)
    pub target: String,
    /// Transaction amount (if present)
    pub amount: Option<f64>,
}

/// Validate & extract data from PromptPay AnyID (Tag 29) QR Code
///
/// # Arguments
/// * `payload` - QR Code Payload
///
/// # Returns
/// Proxy type, target identifier and optional amount or None if payload invalid
pub fn any_id(payload: &str) -> Option<AnyIdData> {
    let ppqr = parse(payload, true, true)?;

    let aid_type = ppqr.get_tag_value("00", None)?;
    let tag29_aid = ppqr.get_tag_value("29", Some("00"))?;

    if aid_type != "01" || tag29_aid != "A000000677010111" {
        return None;
    }

    // Resolve proxy type from the sub-tag ID that is present
    let (r#type, mut target) = [
        ProxyType::Msisdn,
        ProxyType::NatId,
        ProxyType::EWalletId,
        ProxyType::BankAcc,
    ]
    .into_iter()
    .find_map(|proxy_type| {
        ppqr.get_tag_value("29", Some(proxy_type.to_code()))
            .map(|value| (proxy_type, value.to_string()))
    })?;

    // Normalise MSISDN back to local format (0XXXXXXXXX)
    if matches!(r#type, ProxyType::Msisdn)
        && target.len() == 13
        && target.starts_with("0066")
        && target.bytes().all(|b| b.is_ascii_digit())
    {
        target = format!("0{}", &target[4..]);
    }

    let amount = match ppqr.get_tag_value("54", None) {
        Some(value) => Some(amount::parse(value)?),
        None => None,
    };

    Some(AnyIdData {
        r#type,
        target,
        amount,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tlv::{encode, tag, with_crc_tag};

    fn msisdn_payload(target: &str) -> String {
        let tag29 = encode(&[tag("00", "A000000677010111"), tag("01", target)]).unwrap();
        with_crc_tag(
            &encode(&[
                tag("00", "01"),
                tag("01", "11"),
                tag("29", &tag29),
                tag("53", "764"),
                tag("58", "TH"),
            ])
            .unwrap(),
            "63",
            true,
        )
        .unwrap()
    }

    #[test]
    fn test_any_id_msisdn_normalisation_needs_13_digits() {
        for target in [
            "0812223333",
            "0066ทดสอ12345",
            "0066ท123456",
            "0066😀1234567",
            "0066😀12345678",
        ] {
            let result = any_id(&msisdn_payload(target)).unwrap();
            assert_eq!(result.r#type, ProxyType::Msisdn);
            assert_eq!(result.target, target);
        }
    }

    #[test]
    fn test_any_id_amount() {
        let cases = [
            (
                "00020101021229370016A000000677010111011300668122233335303764540530.005802TH6304F9BA",
                30.0,
            ),
            (
                "00020101021229370016A0000006770101110113006681222333353037645402.55802TH6304ABA2",
                0.5,
            ),
            (
                "00020101021229370016A00000067701011101130066812223333530376454025.5802TH63040D8C",
                5.0,
            ),
            (
                "00020101021229370016A000000677010111011300668122233335303764540800012.505802TH630453F3",
                12.5,
            ),
            (
                "00020101021229370016A00000067701011101130066812223333530376454131234567890.125802TH63048AD4",
                1234567890.12,
            ),
        ];
        for (payload, expected) in cases {
            let result = any_id(payload).unwrap();
            assert_eq!(result.target, "0812223333");
            assert_eq!(result.amount, Some(expected));
        }
    }

    #[test]
    fn test_any_id_rejects_invalid_amount() {
        let payloads = [
            "00020101021129370016A0000006770101110113006681222333353037645406 12.5x5802TH6304B3DA",
            "00020101021129370016A00000067701011101130066812223333530376454031e35802TH63046451",
            "00020101021129370016A0000006770101110113006681222333353037645408Infinity5802TH6304021A",
            "00020101021129370016A0000006770101110113006681222333353037645402-05802TH6304AEE6",
        ];
        for payload in payloads {
            assert!(parse(payload, true, true).is_some());
            assert_eq!(any_id(payload), None, "{payload}");
        }

        for amount in ["-1", "1.2.3", ".", "12345678901.12"] {
            let tag29 =
                encode(&[tag("00", "A000000677010111"), tag("01", "0066812223333")]).unwrap();
            let payload = with_crc_tag(
                &encode(&[
                    tag("00", "01"),
                    tag("01", "12"),
                    tag("29", &tag29),
                    tag("53", "764"),
                    tag("54", amount),
                    tag("58", "TH"),
                ])
                .unwrap(),
                "63",
                true,
            )
            .unwrap();
            assert!(parse(&payload, true, true).is_some());
            assert_eq!(any_id(&payload), None, "{amount:?}");
        }
    }
}
