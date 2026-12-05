use crate::tlv::{encode, get_tag, with_crc_tag, TlvTag};

#[derive(Debug, Clone)]
pub struct EmvCoQr {
    payload: String,
    tags: Vec<TlvTag>,
}

impl EmvCoQr {
    pub fn new(payload: String, tags: Vec<TlvTag>) -> Self {
        Self { payload, tags }
    }

    pub fn get_tag(&self, tag_id: &str, sub_tag_id: Option<&str>) -> Option<&TlvTag> {
        get_tag(&self.tags, tag_id, sub_tag_id)
    }

    pub fn get_tag_value(&self, tag_id: &str, sub_tag_id: Option<&str>) -> Option<&str> {
        self.get_tag(tag_id, sub_tag_id)
            .map(|tag| tag.value.as_str())
    }

    pub fn get_tags(&self) -> &[TlvTag] {
        &self.tags
    }

    pub fn get_payload(&self) -> &str {
        &self.payload
    }

    pub fn validate(&self, crc_tag_id: &str) -> bool {
        let tags: Vec<TlvTag> = self
            .tags
            .iter()
            .filter(|tag| tag.id != crc_tag_id)
            .cloned()
            .collect();

        let Ok(payload) = encode(&tags) else {
            return false;
        };

        [true, false].into_iter().any(|upper_case| {
            with_crc_tag(&payload, crc_tag_id, upper_case)
                .is_ok_and(|expected| self.payload == expected)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tlv::tag;

    #[test]
    fn test_emvco_qr_validation_is_false_when_it_cannot_encode() {
        let payload = "0002010102116304AD0A".to_string();
        let qr = EmvCoQr::new(payload.clone(), vec![tag("00", "01"), tag("0", "11")]);
        assert!(!qr.validate("63"));

        let qr = EmvCoQr::new(payload.clone(), vec![tag("00", "01"), tag("01", "")]);
        assert!(!qr.validate("63"));

        let tags = crate::tlv::decode(&payload).unwrap();
        let qr = EmvCoQr::new(payload, tags);
        assert!(!qr.validate("063"));
        assert!(!qr.validate(""));
    }
}
