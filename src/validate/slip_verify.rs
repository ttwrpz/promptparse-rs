use crate::parser::parse;

#[derive(Debug, Clone, PartialEq)]
pub struct SlipVerifyData {
    pub sending_bank: String,
    pub trans_ref: String,
}

/// Validate & extract data from Slip Verify QR (for use with Bank Open API)
///
/// # Arguments
/// * `payload` - QR Code Payload
/// * `crc_auto_fix` - Attempt to fix bad checksum from bank app
///
/// # Returns
/// Bank code and Transaction reference or None if payload invalid
pub fn slip_verify(payload: &str, crc_auto_fix: bool) -> Option<SlipVerifyData> {
    let mut payload = payload.to_string();

    if crc_auto_fix {
        if let Some(idx) = payload.rfind("9104") {
            let (head, crc) = payload.split_at(idx + 4);
            if (1..4).contains(&crc.chars().count()) {
                // Pad the CRC with leading zeros to make it 4 characters
                payload = format!("{head}{crc:0>4}");
            }
        }
    }

    let ppqr = parse(&payload, true, true)?;

    let api_type = ppqr.get_tag_value("00", Some("00"))?;
    if api_type != "000001" {
        return None;
    }

    let sending_bank = ppqr.get_tag_value("00", Some("01"))?;
    let trans_ref = ppqr.get_tag_value("00", Some("02"))?;

    Some(SlipVerifyData {
        sending_bank: sending_bank.to_string(),
        trans_ref: trans_ref.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slip_verify_invalid_api_type() {
        // This would be a payload with wrong API type
        let payload = "004000060000020103014022000111222233344ABCD125102TH9104XXXX";
        assert!(slip_verify(payload, true).is_none());
    }

    #[test]
    fn test_slip_verify_crc_auto_fix() {
        let payload = "0041000600000101030140220REF11XXXXXXXXXXXXXXX5102TH9104E27";
        let expected = SlipVerifyData {
            sending_bank: "014".to_string(),
            trans_ref: "REF11XXXXXXXXXXXXXXX".to_string(),
        };
        assert_eq!(slip_verify(payload, true), Some(expected));
        assert_eq!(slip_verify(payload, false), None);

        let cases = [
            ("0028000600000101030140207REF15055102TH91044", "REF1505"),
            ("0027000600000101030140206REF2785102TH91044D", "REF278"),
            ("0025000600000101030140204REF25102TH910465A", "REF2"),
        ];
        for (payload, trans_ref) in cases {
            let expected = SlipVerifyData {
                sending_bank: "014".to_string(),
                trans_ref: trans_ref.to_string(),
            };
            assert_eq!(slip_verify(payload, true), Some(expected));
            assert_eq!(slip_verify(payload, false), None);
        }

        for payload in [
            "004100060000010103014022000111222233344ABCD125102TH9104ก",
            "004100060000010103014022000111222233344ABCD125102TH9104",
            "0025000600000101030140204REF25102TH910465A00",
            "0025000600000101030140204REF25102TH9104😀",
        ] {
            assert_eq!(slip_verify(payload, true), None, "{payload}");
        }
    }
}
