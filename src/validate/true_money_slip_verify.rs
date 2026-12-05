use crate::parser::parse;

#[derive(Debug, Clone, PartialEq)]
pub struct TrueMoneySlipVerifyData {
    pub event_type: String,
    pub transaction_id: String,
    pub date: String,
}

/// Validate & extract data from TrueMoney Slip Verify QR
///
/// # Arguments
/// * `payload` - QR Code Payload
///
/// # Returns
/// Type, Transaction ID and Date (DDMMYYYY) or None if payload invalid
pub fn true_money_slip_verify(payload: &str) -> Option<TrueMoneySlipVerifyData> {
    let ppqr = parse(payload, true, true)?;

    if ppqr.get_tag_value("00", Some("00")) != Some("01")
        || ppqr.get_tag_value("00", Some("01")) != Some("01")
    {
        return None;
    }

    let event_type = ppqr.get_tag_value("00", Some("02"))?;
    let transaction_id = ppqr.get_tag_value("00", Some("03"))?;
    let date = ppqr.get_tag_value("00", Some("04"))?;

    Some(TrueMoneySlipVerifyData {
        event_type: event_type.to_string(),
        transaction_id: transaction_id.to_string(),
        date: date.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(event_type: &str, transaction_id: &str, date: &str) -> Option<TrueMoneySlipVerifyData> {
        Some(TrueMoneySlipVerifyData {
            event_type: event_type.to_string(),
            transaction_id: transaction_id.to_string(),
            date: date.to_string(),
        })
    }

    #[test]
    fn test_true_money_slip_verify_extraction() {
        assert_eq!(
            true_money_slip_verify(
                "00550002010102010203P2P0320TXN123456789012345670408010120249104521f"
            ),
            data("P2P", "TXN12345678901234567", "01012024")
        );
    }

    #[test]
    fn test_true_money_slip_verify_needs_every_marker_and_field() {
        let payloads = [
            // Sub tag 01 is "02"
            "001200020101020291043980",
            // Sub tag 00 is "02"
            "00190002020102010203P2P91045b80",
            "00190002020102020203P2P91045e1f",
            // No sub tag 00
            "00310102010203P2P0302TX0408010120249104f79e",
            // No sub tag 02
            "00300002010102010302TX0408010120249104d4b5",
            // No sub tag 03
            "00310002010102010203P2P040801012024910465f4",
            // No sub tag 04
            "00250002010102010203P2P0302TX91045b12",
        ];
        for payload in payloads {
            assert!(parse(payload, true, true).is_some(), "{payload}");
            assert_eq!(true_money_slip_verify(payload), None, "{payload}");
        }
    }
}
