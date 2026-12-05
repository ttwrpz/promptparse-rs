use crate::parser::parse;
use crate::utils::amount;

#[derive(Debug, Clone, PartialEq)]
pub struct BillPaymentData {
    /// Biller ID
    pub biller_id: String,
    /// Reference 1 (required)
    pub ref1: String,
    /// Reference 2 (if present)
    pub ref2: Option<String>,
    /// (Undocumented) Reference 3 (if present)
    pub ref3: Option<String>,
    /// Transaction amount (if present)
    pub amount: Option<f64>,
}

/// Validate & extract data from PromptPay Bill Payment (Tag 30) QR Code
///
/// # Arguments
/// * `payload` - QR Code Payload
///
/// # Returns
/// Biller ID, references and optional amount or None if payload invalid
pub fn bill_payment(payload: &str) -> Option<BillPaymentData> {
    let ppqr = parse(payload, true, true)?;

    let aid_type = ppqr.get_tag_value("00", None)?;
    let tag30_aid = ppqr.get_tag_value("30", Some("00"))?;

    if aid_type != "01" || tag30_aid != "A000000677010112" {
        return None;
    }

    let biller_id = ppqr
        .get_tag_value("30", Some("01"))
        .filter(|s| !s.is_empty())?;
    let ref1 = ppqr
        .get_tag_value("30", Some("02"))
        .filter(|s| !s.is_empty())?;

    let ref2 = ppqr.get_tag_value("30", Some("03")).map(|s| s.to_string());
    let ref3 = ppqr.get_tag_value("62", Some("07")).map(|s| s.to_string());

    let amount = match ppqr.get_tag_value("54", None) {
        Some(value) => Some(amount::parse(value)?),
        None => None,
    };

    Some(BillPaymentData {
        biller_id: biller_id.to_string(),
        ref1: ref1.to_string(),
        ref2,
        ref3,
        amount,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bill_payment_amount() {
        let result = bill_payment(
            "00020101021130300016A000000677010112010110201253037645402.55802TH6304E8D9",
        )
        .unwrap();
        assert_eq!(result.biller_id, "1");
        assert_eq!(result.ref1, "2");
        assert_eq!(result.amount, Some(0.5));
    }

    #[test]
    fn test_bill_payment_rejects_invalid_amount() {
        let payloads =
            ["00020101021130300016A0000006770101120101102012530376454031e35802TH6304B257"];
        for payload in payloads {
            assert!(parse(payload, true, true).is_some());
            assert_eq!(bill_payment(payload), None, "{payload}");
        }
    }
}
