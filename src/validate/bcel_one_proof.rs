use crate::parser::parse;

#[derive(Debug, Clone, PartialEq)]
pub struct BcelOneProofData {
    pub r#type: Option<String>,
    pub ticket: Option<String>,
    pub fccref: Option<String>,
}

/// Validate & extract data from BCEL OneProof QR
///
/// # Arguments
/// * `payload` - QR Code Payload
///
/// # Returns
/// Type, Ticket No. and Reference No. or None if payload invalid
pub fn bcel_one_proof(payload: &str) -> Option<BcelOneProofData> {
    let ppqr = parse(payload, true, true)?;

    if ppqr.get_tag_value("00", None) != Some("01")
        || ppqr.get_tag_value("01", None) != Some("11")
        || !matches!(
            ppqr.get_tag_value("33", Some("00")),
            Some("BCEL" | "ONEPROOF")
        )
    {
        return None;
    }

    let r#type = ppqr.get_tag_value("33", Some("02")).map(|s| s.to_string());
    let ticket = ppqr.get_tag_value("33", Some("03")).map(|s| s.to_string());
    let fccref = ppqr.get_tag_value("33", Some("04")).map(|s| s.to_string());

    Some(BcelOneProofData {
        r#type,
        ticket,
        fccref,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(
        r#type: Option<&str>,
        ticket: Option<&str>,
        fccref: Option<&str>,
    ) -> Option<BcelOneProofData> {
        Some(BcelOneProofData {
            r#type: r#type.map(str::to_string),
            ticket: ticket.map(str::to_string),
            fccref: fccref.map(str::to_string),
        })
    }

    #[test]
    fn test_bcel_one_proof_valid() {
        assert_eq!(
            bcel_one_proof("00020101021133180008ONEPROOF0302TK6304B73A"),
            data(None, Some("TK"), None)
        );
    }

    #[test]
    fn test_bcel_one_proof_needs_every_marker() {
        let payloads = [
            // Tag 00 is "02"
            "00020201021133140004BCEL0302TK6304FB22",
            // Tag 01 is "12"
            "00020101021233140004BCEL0302TK63045534",
            // Tag 33 sub tag 00 is "X"
            "00020101021133110001X0302TK63045623",
            // Tag 33 has no sub tag 00
            "00020101021133060302TK6304F8E7",
            // Tag 33 sub tag 00 is "X"
            "00020101021133050001X63048A2D",
            // Tag 00 is "02" and tag 01 is "12"
            "00020201021233250004BCEL0201T0302TK0402FC63044CDD",
            "00020201021233180008ONEPROOF0302TK63040ED5",
            // Tag 00 is "02" and tag 33 sub tag 00 is "X"
            "00020201021133110001X0402FC630490E3",
            // No marker matches
            "00020201021233100001X0201T63046DA9",
        ];
        for payload in payloads {
            assert!(parse(payload, true, true).is_some(), "{payload}");
            assert_eq!(bcel_one_proof(payload), None, "{payload}");
        }
    }

    #[test]
    fn test_bcel_one_proof_bad_crc() {
        assert_eq!(
            bcel_one_proof("00020101021133250004BCEL0201T0302TK0402FC6304DB5F"),
            None
        );
    }
}
