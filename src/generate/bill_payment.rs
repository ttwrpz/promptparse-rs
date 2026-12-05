use crate::generate::require;
use crate::tlv::{encode, tag, with_crc_tag};
use crate::utils::amount;
use crate::Result;

#[derive(Debug, Clone)]
pub struct BillPaymentConfig {
    /// Biller ID (National ID or Tax ID + Suffix)
    pub biller_id: String,
    /// Transaction amount
    pub amount: Option<f64>,
    /// Reference 1
    pub ref1: String,
    /// Reference 2
    pub ref2: Option<String>,
    /// (Undocumented) Reference 3
    pub ref3: Option<String>,
}

/// Generate PromptPay Bill Payment (Tag 30) QR Code
pub fn bill_payment(config: BillPaymentConfig) -> Result<String> {
    require(&config.biller_id, "biller_id")?;
    require(&config.ref1, "ref1")?;
    let amount = amount::format(config.amount)?;
    let ref2 = config.ref2.filter(|ref2| !ref2.is_empty());
    let ref3 = config.ref3.filter(|ref3| !ref3.is_empty());

    let mut tag30_data = vec![
        tag("00", "A000000677010112"),
        tag("01", &config.biller_id),
        tag("02", &config.ref1),
    ];

    if let Some(ref2) = &ref2 {
        tag30_data.push(tag("03", ref2));
    }

    let mut payload = vec![
        tag("00", "01"),
        tag("01", if amount.is_none() { "11" } else { "12" }),
        tag("30", &encode(&tag30_data)?),
        tag("53", "764"),
        tag("58", "TH"),
    ];

    if let Some(amount) = &amount {
        payload.push(tag("54", amount));
    }

    if let Some(ref3) = ref3 {
        let tag62_data = vec![tag("07", &ref3)];
        payload.push(tag("62", &encode(&tag62_data)?));
    }

    with_crc_tag(&encode(&payload)?, "63", true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PromptParseError;

    fn config(amount: Option<f64>, ref2: Option<&str>, ref3: Option<&str>) -> BillPaymentConfig {
        BillPaymentConfig {
            biller_id: "1".to_string(),
            amount,
            ref1: "2".to_string(),
            ref2: ref2.map(str::to_string),
            ref3: ref3.map(str::to_string),
        }
    }

    #[test]
    fn test_bill_payment_optional_values_and_amount_format() {
        let minimal = "00020101021130300016A000000677010112010110201253037645802TH6304C1C0";
        assert_eq!(
            bill_payment(config(None, Some(""), Some(""))).unwrap(),
            minimal
        );
        assert_eq!(
            bill_payment(config(Some(0.0), None, None)).unwrap(),
            minimal
        );
        assert_eq!(
            bill_payment(config(Some(-0.0), None, None)).unwrap(),
            minimal
        );

        assert_eq!(
            bill_payment(config(Some(2.675), Some("R2"), Some("R3"))).unwrap(),
            "00020101021230360016A00000067701011201011020120302R253037645802TH54042.6762060702R363045AF3"
        );
        assert_eq!(
            bill_payment(config(Some(9999999999.99), None, None)).unwrap(),
            "00020101021230300016A000000677010112010110201253037645802TH54139999999999.996304E7BC"
        );
    }

    #[test]
    fn test_bill_payment_rejects_invalid_input() {
        for amount in [f64::NAN, f64::INFINITY, -1.0, 10000000000.0] {
            assert!(
                matches!(
                    bill_payment(config(Some(amount), None, None)),
                    Err(PromptParseError::InvalidAmount)
                ),
                "{amount}"
            );
        }

        let mut empty_biller_id = config(None, None, None);
        empty_biller_id.biller_id = String::new();
        assert!(matches!(
            bill_payment(empty_biller_id),
            Err(PromptParseError::MissingRequiredField(field)) if field == "biller_id"
        ));

        let mut empty_ref1 = config(None, None, None);
        empty_ref1.ref1 = String::new();
        assert!(matches!(
            bill_payment(empty_ref1),
            Err(PromptParseError::MissingRequiredField(field)) if field == "ref1"
        ));

        assert_eq!(
            bill_payment(config(None, None, Some(&"3".repeat(95)))).unwrap(),
            "00020101021130300016A000000677010112010110201253037645802TH62990795333333333333333333333333333333333333333333333333333333333333333333333333333333333333333333333336304530B"
        );
        assert!(matches!(
            bill_payment(config(None, None, Some(&"3".repeat(96)))),
            Err(PromptParseError::InvalidTlv)
        ));

        let mut long_biller_id = config(None, None, None);
        long_biller_id.biller_id = "1".repeat(70);
        assert_eq!(
            bill_payment(long_biller_id.clone()).unwrap(),
            "00020101021130990016A000000677010112017011111111111111111111111111111111111111111111111111111111111111111111110201253037645802TH6304032E"
        );
        long_biller_id.biller_id.push('1');
        assert!(matches!(
            bill_payment(long_biller_id),
            Err(PromptParseError::InvalidTlv)
        ));
    }
}
