/// Generate a UCS-2-like Hex string for Tag 81
///
/// This method is equivalent to:
/// `Buffer.from(message, 'utf16le').swap16().toString('hex').toUpperCase()`
///
/// # Arguments
/// * `message` - Message to encode
///
/// # Returns
/// Hex string of provided message
pub fn encode_tag81(message: &str) -> String {
    message
        .encode_utf16()
        .map(|unit| format!("{unit:04X}"))
        .collect::<Vec<String>>()
        .join("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_tag81() {
        assert_eq!(encode_tag81(""), "");
        assert_eq!(encode_tag81("åäö"), "00E500E400F6");
        assert_eq!(encode_tag81("a\u{1F600}b"), "0061D83DDE000062");
        assert_eq!(encode_tag81("𠀋"), "D840DC0B");
    }
}
