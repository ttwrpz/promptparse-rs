use crate::error::PromptParseError;
use crate::utils::checksum::crc16_xmodem;
use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq)]
pub struct TlvTag {
    /// Tag ID
    pub id: String,
    /// Tag Value
    pub value: String,
    /// Sub Tags
    pub sub_tags: Option<Vec<TlvTag>>,
    /// Tag Length
    pub length: usize,
}

impl TlvTag {
    pub fn new(id: String, value: String) -> Self {
        Self {
            length: value.chars().count(),
            id,
            value,
            sub_tags: None,
        }
    }

    pub fn with_sub_tags(id: String, value: String, sub_tags: Vec<TlvTag>) -> Self {
        Self {
            length: value.chars().count(),
            id,
            value,
            sub_tags: Some(sub_tags),
        }
    }
}

/// Decode TLV string into array of TLV Tags
pub fn decode(payload: &str) -> Result<Vec<TlvTag>, PromptParseError> {
    let chars: Vec<char> = payload.chars().collect();
    let mut tags = Vec::new();

    let mut idx = 0;
    while idx < chars.len() {
        let id = slice_chars(&chars, idx, idx + 2);
        let len = slice_chars(&chars, idx + 2, idx + 4);
        if !is_two_digits(&id) || !is_two_digits(&len) {
            return Err(PromptParseError::InvalidTlv);
        }

        let length: usize = len.parse().map_err(|_| PromptParseError::InvalidTlv)?;
        if length < 1 || idx + 4 + length > chars.len() {
            return Err(PromptParseError::InvalidTlv);
        }

        let value = slice_chars(&chars, idx + 4, idx + 4 + length);
        tags.push(TlvTag {
            id,
            value,
            sub_tags: None,
            length,
        });
        idx += length + 4;
    }

    Ok(tags)
}

/// Collect the characters in `start..end` into a string, clamped to the end of `chars`
fn slice_chars(chars: &[char], start: usize, end: usize) -> String {
    let end = end.min(chars.len());
    let start = start.min(end);
    chars[start..end].iter().collect()
}

/// Check that `value` is exactly two ASCII digits
fn is_two_digits(value: &str) -> bool {
    value.len() == 2 && value.bytes().all(|b| b.is_ascii_digit())
}

/// Encode TLV Tags array into TLV string
pub fn encode(tags: &[TlvTag]) -> Result<String, PromptParseError> {
    let mut payload = String::new();

    for tag in tags {
        if !is_two_digits(&tag.id) || !(1..=99).contains(&tag.length) {
            return Err(PromptParseError::InvalidTlv);
        }

        let content = match &tag.sub_tags {
            Some(sub_tags) => Cow::Owned(encode(sub_tags)?),
            None => Cow::Borrowed(tag.value.as_str()),
        };
        if content.chars().count() != tag.length {
            return Err(PromptParseError::InvalidTlv);
        }

        payload.push_str(&tag.id);
        payload.push_str(&format!("{:02}", tag.length));
        payload.push_str(&content);
    }

    Ok(payload)
}

/// Generate CRC Checksum for provided string
pub fn checksum(payload: &str, upper_case: bool) -> String {
    let mut sum = format!("{:x}", crc16_xmodem(payload, 0xffff));
    if upper_case {
        sum = sum.to_uppercase();
    }
    format!("{sum:0>4}")
}

/// Get TLV string combined with CRC Tag
pub fn with_crc_tag(
    payload: &str,
    crc_tag_id: &str,
    upper_case: bool,
) -> Result<String, PromptParseError> {
    if !(1..=2).contains(&crc_tag_id.len()) || !crc_tag_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(PromptParseError::InvalidTlv);
    }

    let mut result = payload.to_string();
    result.push_str(&format!("{crc_tag_id:0>2}"));
    result.push_str("04");
    result.push_str(&checksum(&result, upper_case));
    Ok(result)
}

/// Get Tag or Sub-tag by Tag ID in array of TLV Tags
pub fn get_tag<'a>(
    tlv_tags: &'a [TlvTag],
    tag_id: &str,
    sub_tag_id: Option<&str>,
) -> Option<&'a TlvTag> {
    let tag = tlv_tags.iter().find(|t| t.id == tag_id)?;

    if let Some(sub_id) = sub_tag_id.filter(|id| !id.is_empty()) {
        return tag.sub_tags.as_ref()?.iter().find(|s| s.id == sub_id);
    }

    Some(tag)
}

/// Create new TLV Tag
pub fn tag(tag_id: &str, value: &str) -> TlvTag {
    TlvTag::new(tag_id.to_string(), value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_empty_payload() {
        assert_eq!(decode("").unwrap(), vec![]);
    }

    #[test]
    fn test_decode_rejects_malformed() {
        let cases = [
            "000201010",
            "0004111101X4222202043333",
            "0X041111",
            "00٠41111",
            "ก0041111",
            "0004ทดสอบ",
            "0004111101002222",
            "000411110104222202103333",
            "5910ร้านทดสอบ",
        ];
        for payload in cases {
            assert!(decode(payload).is_err(), "{payload:?}");
        }
    }

    #[test]
    fn test_tag_length_counts_code_points() {
        assert_eq!(tag("59", "𠀋テスト店").length, 5);
        assert_eq!(tag("59", "ร้านทดสอบ").length, 9);
        assert_eq!(
            TlvTag::new("59".to_string(), "𠀋テスト店".to_string()).length,
            5
        );

        let sub_tags = vec![tag("00", "ทดสอบ")];
        let value = encode(&sub_tags).unwrap();
        assert_eq!(value, "0005ทดสอบ");
        assert_eq!(
            TlvTag::with_sub_tags("62".to_string(), value, sub_tags).length,
            9
        );
    }

    fn raw_tag(id: &str, length: usize) -> TlvTag {
        TlvTag {
            id: id.to_string(),
            value: "x".to_string(),
            sub_tags: None,
            length,
        }
    }

    #[test]
    fn test_encode_length_from_1_to_99() {
        assert_eq!(encode(&[raw_tag("00", 1)]).unwrap(), "0001x");

        let value = "x".repeat(99);
        assert_eq!(
            encode(&[tag("59", &value)]).unwrap(),
            format!("5999{value}")
        );
    }

    #[test]
    fn test_encode_rejects_length_out_of_range() {
        for length in [0, 100, 123] {
            assert!(matches!(
                encode(&[tag("00", "01"), raw_tag("01", length)]),
                Err(PromptParseError::InvalidTlv)
            ));
        }
        assert!(matches!(
            encode(&[tag("59", &"x".repeat(100))]),
            Err(PromptParseError::InvalidTlv)
        ));
        assert!(matches!(
            encode(&[tag("59", "")]),
            Err(PromptParseError::InvalidTlv)
        ));
    }

    #[test]
    fn test_encode_rejects_invalid_id() {
        for id in ["", "0", "000", "0a", "٠٠", "😀"] {
            assert!(
                matches!(encode(&[raw_tag(id, 1)]), Err(PromptParseError::InvalidTlv)),
                "{id:?}"
            );
        }
    }

    #[test]
    fn test_encode_rejects_length_mismatch() {
        for length in [1, 2, 15] {
            let tag = TlvTag {
                id: "59".to_string(),
                value: "ทดสอบ".to_string(),
                sub_tags: None,
                length,
            };
            assert!(
                matches!(encode(&[tag]), Err(PromptParseError::InvalidTlv)),
                "{length}"
            );
        }
        assert!(matches!(
            encode(&[raw_tag("00", 5)]),
            Err(PromptParseError::InvalidTlv)
        ));
        assert!(matches!(
            encode(&[raw_tag("00", 99)]),
            Err(PromptParseError::InvalidTlv)
        ));

        let parent = |sub_tags: Vec<TlvTag>| {
            TlvTag::with_sub_tags("62".to_string(), "0001x".to_string(), sub_tags)
        };
        assert!(matches!(
            encode(&[parent(vec![tag("00", "xy")])]),
            Err(PromptParseError::InvalidTlv)
        ));
        assert!(matches!(
            encode(&[parent(vec![])]),
            Err(PromptParseError::InvalidTlv)
        ));
        assert!(matches!(
            encode(&[parent(vec![raw_tag("00", 2)])]),
            Err(PromptParseError::InvalidTlv)
        ));
    }

    #[test]
    fn test_encode_rejects_invalid_sub_tag() {
        let parent = |sub_tag: TlvTag| {
            TlvTag::with_sub_tags("29".to_string(), "0001x".to_string(), vec![sub_tag])
        };
        assert!(matches!(
            encode(&[parent(raw_tag("0", 1))]),
            Err(PromptParseError::InvalidTlv)
        ));
        assert!(matches!(
            encode(&[parent(raw_tag("00", 100))]),
            Err(PromptParseError::InvalidTlv)
        ));
    }

    #[test]
    fn test_with_crc_tag_rejects_invalid_id() {
        for id in ["", "123", "6a", "a", "٦", "a😀", "😀a"] {
            assert!(
                matches!(
                    with_crc_tag("000201", id, true),
                    Err(PromptParseError::InvalidTlv)
                ),
                "{id:?}"
            );
        }
    }
}
