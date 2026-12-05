use crate::bot_barcode::BotBarcode;
use crate::emvco_qr::EmvCoQr;
use crate::tlv::{checksum, decode};

/// Parse any EMVCo-compatible QR Code data string
///
/// # Arguments
/// * `payload` - QR Code data string from the scanner
/// * `strict` - Validate CRC checksum before parsing the entire string
/// * `sub_tags` - Parse TLV Sub-tags (If exists)
///
/// # Returns
/// QR Instance with TLV Tags
pub fn parse(payload: &str, strict: bool, sub_tags: bool) -> Option<EmvCoQr> {
    if !has_tlv_prefix(payload) {
        return None;
    }

    if strict {
        let crc_start = payload
            .char_indices()
            .rev()
            .nth(3)
            .map_or(0, |(idx, _)| idx);
        let expected = payload[crc_start..].to_uppercase();
        let calculated = checksum(&payload[..crc_start], true);
        if expected != calculated {
            return None;
        }
    }

    let mut tags = decode(payload).ok()?;
    if tags.is_empty() {
        return None;
    }

    if strict && tags[tags.len() - 1].length != 4 {
        return None;
    }

    if sub_tags {
        for tag in &mut tags {
            if !has_tlv_prefix(&tag.value) {
                continue;
            }

            if let Ok(sub) = decode(&tag.value) {
                if !sub.is_empty() {
                    tag.sub_tags = Some(sub);
                }
            }
        }
    }

    Some(EmvCoQr::new(payload.to_string(), tags))
}

/// Match the upstream pattern `/^\d{4}.+/`
fn has_tlv_prefix(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() > 4
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && value[4..]
            .chars()
            .next()
            .is_some_and(|c| !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
}

/// Parse barcode data string (BOT Barcode Standard)
///
/// # Arguments
/// * `payload` - Barcode data string from the scanner
///
/// # Returns
/// BOT Barcode Instance
pub fn parse_barcode(payload: &str) -> Option<BotBarcode> {
    BotBarcode::from_string(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_payload_ending_in_multibyte_characters() {
        assert!(parse("0004ทดสอ", true, true).is_none());
        assert!(parse("0004ทดสอ", false, true).is_some());
        assert!(parse("0004ทดสอบ", false, true).is_none());
    }

    #[test]
    fn test_parse_tlv_prefix_gate() {
        assert!(parse("0001x", false, true).is_some());
        assert!(parse("0001\n", false, true).is_none());
        assert!(parse("0001\r", false, true).is_none());
        assert!(parse("0001\u{2028}", false, true).is_none());
        assert!(parse("0001\u{2029}", false, true).is_none());

        let qr = parse("00050001x", false, true).unwrap();
        let sub_tags = qr.get_tag("00", None).unwrap().sub_tags.as_ref().unwrap();
        assert_eq!(sub_tags.len(), 1);
        assert_eq!(sub_tags[0].value, "x");

        let qr = parse("00050001\n", false, true).unwrap();
        assert!(qr.get_tag("00", None).unwrap().sub_tags.is_none());
    }
}
