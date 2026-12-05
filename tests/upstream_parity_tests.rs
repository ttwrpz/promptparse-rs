use promptparse::generate::{
    any_id, bill_payment, bot_barcode, true_money, AnyIdConfig, BillPaymentConfig,
    BotBarcodeConfig, ProxyType, TrueMoneyConfig,
};
use promptparse::{
    encode, get_tag, parse, parse_barcode, tag, validate, with_crc_tag, BotBarcode,
    PromptParseError, TlvTag,
};

const ANY_ID_PAYLOAD: &str =
    "00020101021129370016A0000006770101110113006681222333353037645802TH63041DCF";

fn msisdn(target: &str, amount: Option<f64>) -> Result<String, PromptParseError> {
    any_id(AnyIdConfig {
        proxy_type: ProxyType::Msisdn,
        target: target.to_string(),
        amount,
    })
}

fn proxy(proxy_type: ProxyType, target: &str) -> Result<String, PromptParseError> {
    any_id(AnyIdConfig {
        proxy_type,
        target: target.to_string(),
        amount: None,
    })
}

fn true_money_with_mobile_no(mobile_no: &str) -> Result<String, PromptParseError> {
    true_money(TrueMoneyConfig {
        mobile_no: mobile_no.to_string(),
        amount: None,
        message: None,
    })
}

fn bot_barcode_with_ref2(ref2: &str) -> Result<String, PromptParseError> {
    bot_barcode(BotBarcodeConfig {
        biller_id: "099400016550100".to_string(),
        ref1: "123456789012".to_string(),
        ref2: Some(ref2.to_string()),
        amount: Some(3649.22),
    })
}

fn msisdn_payload(target: &str) -> String {
    let tag29 = encode(&[tag("00", "A000000677010111"), tag("01", target)]).unwrap();
    let tags = vec![
        tag("00", "01"),
        tag("01", "11"),
        tag("29", &tag29),
        tag("53", "764"),
        tag("58", "TH"),
    ];
    with_crc_tag(&encode(&tags).unwrap(), "63", true).unwrap()
}

fn barcode_with_amount(amount: &str) -> Option<BotBarcode> {
    parse_barcode(&format!("|a\rb\rc\r{amount}"))
}

fn bot_barcode_string(amount: f64) -> String {
    BotBarcode::new(
        "a".to_string(),
        "b".to_string(),
        Some("c".to_string()),
        Some(amount),
    )
    .to_string()
}

fn any_id_payload_with_amount(amount: &str) -> String {
    let tag29 = encode(&[tag("00", "A000000677010111"), tag("01", "0066812223333")]).unwrap();
    let tags = vec![
        tag("00", "01"),
        tag("01", "12"),
        tag("29", &tag29),
        tag("53", "764"),
        tag("54", amount),
        tag("58", "TH"),
    ];
    with_crc_tag(&encode(&tags).unwrap(), "63", true).unwrap()
}

fn bill_payload_with_amount(amount: &str) -> String {
    let tag30 = encode(&[
        tag("00", "A000000677010112"),
        tag("01", "099999999999999"),
        tag("02", "REF1"),
    ])
    .unwrap();
    let tags = vec![
        tag("00", "01"),
        tag("01", "12"),
        tag("30", &tag30),
        tag("53", "764"),
        tag("54", amount),
        tag("58", "TH"),
    ];
    with_crc_tag(&encode(&tags).unwrap(), "63", true).unwrap()
}

/// Valid inputs give the same output as upstream 1.7.1
mod valid_inputs_match_upstream {
    use super::*;

    #[test]
    fn test_validators_extract_all_fields() {
        let data =
            validate::bcel_one_proof("00020101021133250004BCEL0201T0302TK0402FC6304DB5E").unwrap();
        assert_eq!(data.r#type.as_deref(), Some("T"));
        assert_eq!(data.ticket.as_deref(), Some("TK"));
        assert_eq!(data.fccref.as_deref(), Some("FC"));

        let data =
            validate::true_money_slip_verify("00370002010102010203P2P0302TX04080101202491045762")
                .unwrap();
        assert_eq!(data.event_type, "P2P");
        assert_eq!(data.transaction_id, "TX");
        assert_eq!(data.date, "01012024");
    }

    #[test]
    fn test_parse_barcode_amount_with_leading_zeros() {
        let barcode = barcode_with_amount("0100").unwrap();
        assert_eq!(barcode.amount, Some(1.0));
        assert_eq!(barcode.to_string(), "|a\rb\rc\r100");
    }

    #[test]
    fn test_bot_barcode_to_string_amounts() {
        let cases = [
            (0.125, "|a\rb\rc\r13"),
            (0.005, "|a\rb\rc\r1"),
            // Upstream writes "114.99999999999999" here. The crate writes whole satang.
            (1.15, "|a\rb\rc\r115"),
        ];
        for (amount, expected) in cases {
            assert_eq!(bot_barcode_string(amount), expected, "{amount}");
        }
    }

    #[test]
    fn test_zero_amount_and_empty_optionals_match_none() {
        let expected = "00020101021129370016A0000006770101110113006681222333353037645802TH63041DCF";
        assert_eq!(msisdn("0812223333", Some(0.0)).unwrap(), expected);
        assert_eq!(msisdn("0812223333", None).unwrap(), expected);

        let expected =
            "00020101021130430016A000000677010112011301122334455660202R153037645802TH6304BEF5";
        let with_empty = bill_payment(BillPaymentConfig {
            biller_id: "0112233445566".to_string(),
            amount: Some(0.0),
            ref1: "R1".to_string(),
            ref2: Some(String::new()),
            ref3: Some(String::new()),
        })
        .unwrap();
        let with_none = bill_payment(BillPaymentConfig {
            biller_id: "0112233445566".to_string(),
            amount: None,
            ref1: "R1".to_string(),
            ref2: None,
            ref3: None,
        })
        .unwrap();
        assert_eq!(with_empty, expected);
        assert_eq!(with_none, expected);

        let expected =
            "00020101021129390016A000000677010111031514000081222333353037645802TH6304F53C";
        let with_empty = true_money(TrueMoneyConfig {
            mobile_no: "0812223333".to_string(),
            amount: Some(0.0),
            message: Some(String::new()),
        })
        .unwrap();
        let with_none = true_money(TrueMoneyConfig {
            mobile_no: "0812223333".to_string(),
            amount: None,
            message: None,
        })
        .unwrap();
        assert_eq!(with_empty, expected);
        assert_eq!(with_none, expected);
    }

    #[test]
    fn test_any_id_amount_rounding() {
        let cases = [
            (
                0.125,
                "00020101021229370016A0000006770101110113006681222333353037645802TH54040.136304F7A3",
            ),
            (
                0.625,
                "00020101021229370016A0000006770101110113006681222333353037645802TH54040.6363043FE2",
            ),
            (
                1.125,
                "00020101021229370016A0000006770101110113006681222333353037645802TH54041.136304B070",
            ),
            (
                0.005,
                "00020101021229370016A0000006770101110113006681222333353037645802TH54040.016304F680",
            ),
        ];
        for (amount, expected) in cases {
            assert_eq!(msisdn("0812223333", Some(amount)).unwrap(), expected);
        }
    }

    #[test]
    fn test_with_crc_tag_one_digit_id_is_zero_padded() {
        assert_eq!(with_crc_tag("000201", "6", true).unwrap(), "0002010604668F");
    }

    #[test]
    fn test_get_tag_empty_sub_tag_id_returns_parent() {
        let parent =
            TlvTag::with_sub_tags("29".to_string(), "000101".to_string(), vec![tag("00", "1")]);
        let tags = vec![parent];
        let found = get_tag(&tags, "29", Some("")).unwrap();
        assert_eq!(found.id, "29");
    }

    #[test]
    fn test_any_id_accepted_targets() {
        assert_eq!(
            proxy(ProxyType::Msisdn, "66812223333").unwrap(),
            ANY_ID_PAYLOAD
        );
        assert_eq!(
            proxy(ProxyType::NatId, "1234567890123").unwrap(),
            "00020101021129370016A0000006770101110213123456789012353037645802TH630433FC"
        );
        assert_eq!(
            proxy(ProxyType::EWalletId, "123456789012345").unwrap(),
            "00020101021129390016A000000677010111031512345678901234553037645802TH6304AC13"
        );
        assert_eq!(
            proxy(ProxyType::BankAcc, "1234567890").unwrap(),
            "00020101021129340016A0000006770101110410123456789053037645802TH6304CC99"
        );
    }

    #[test]
    fn test_encode_length_in_code_points() {
        let tags = vec![
            TlvTag {
                id: "59".to_string(),
                value: "ทดสอบ".to_string(),
                sub_tags: None,
                length: 5,
            },
            TlvTag::with_sub_tags("62".to_string(), "0001x".to_string(), vec![tag("00", "x")]),
        ];
        assert_eq!(encode(&tags).unwrap(), "5905ทดสอบ62050001x");
    }

    #[test]
    fn test_bot_barcode_ref2_with_line_feed() {
        assert_eq!(
            bot_barcode_with_ref2("670429\n").unwrap(),
            "|099400016550100\r123456789012\r670429\n\r364922"
        );
    }

    #[test]
    fn test_parse_barcode_zero_amount_output() {
        for amount in ["0", "00", "000"] {
            let barcode = barcode_with_amount(amount).unwrap();
            assert_eq!(barcode.to_string(), "|a\rb\rc\r0");
            assert_eq!(
                barcode.to_qr_tag30().unwrap(),
                "00020101021130350016A0000006770101120101a0201b0301c53037645802TH63040E4A"
            );
        }
    }

    #[test]
    fn test_validate_crc_upper_and_lower_case() {
        let upper = parse(ANY_ID_PAYLOAD, false, true).unwrap();
        assert!(upper.validate("63"));

        let payload = "00020101021129370016A0000006770101110113006681222333353037645802TH";
        let lower_payload = with_crc_tag(payload, "63", false).unwrap();
        assert_eq!(
            lower_payload,
            "00020101021129370016A0000006770101110113006681222333353037645802TH63041dcf"
        );
        let lower = parse(&lower_payload, false, true).unwrap();
        assert!(lower.validate("63"));
    }

    #[test]
    fn test_validate_any_id_msisdn_normalisation() {
        let cases = [
            ("0066812223333", "0812223333"),
            ("0066000000000", "0000000000"),
            ("066812223333", "066812223333"),
            ("00066812223333", "00066812223333"),
            ("1066812223333", "1066812223333"),
        ];
        for (target, expected) in cases {
            let data = validate::any_id(&msisdn_payload(target)).unwrap();
            assert_eq!(data.r#type, ProxyType::Msisdn);
            assert_eq!(data.target, expected);
        }
    }
}

/// Invalid inputs give an error or `None`
mod invalid_inputs_are_rejected {
    use super::*;

    #[test]
    fn test_validators_reject_missing_markers() {
        assert!(validate::bcel_one_proof(ANY_ID_PAYLOAD).is_none());
        let payload = "00020101021129370016A0000006770101110113006681222333353037645802TH63041DCE";
        assert!(validate::bcel_one_proof(payload).is_none());

        for payload in [
            "00240102010203P2P0302TX0401D9104D49A",
            "00190002010102020203P2P91045E6D",
        ] {
            assert!(
                validate::true_money_slip_verify(payload).is_none(),
                "{payload}"
            );
        }
    }

    #[test]
    fn test_parse_barcode_five_fields_returns_none() {
        assert!(parse_barcode("|a\rb\rc\r100\rextra").is_none());
    }

    #[test]
    fn test_parse_barcode_amount_not_ascii_digits() {
        for amount in ["12abc", "abc", " 5", "1.5", "0x10"] {
            assert!(barcode_with_amount(amount).is_none(), "{amount:?}");
        }
    }

    #[test]
    fn test_bot_barcode_to_string_negative_amount_is_zero() {
        assert_eq!(bot_barcode_string(-2.5), "|a\rb\rc\r0");
    }

    #[test]
    fn test_any_id_msisdn_target_not_10_or_11_digits() {
        let targets = [
            "0066812223333",
            "12345678901234",
            "812223333",
            "08122233334",
            "6681222333",
            "668122233334",
        ];
        for target in targets {
            assert!(
                matches!(
                    msisdn(target, None),
                    Err(PromptParseError::InvalidMobileNumber)
                ),
                "{target:?}"
            );
        }
    }

    #[test]
    fn test_any_id_nan_amount() {
        assert!(matches!(
            msisdn("0812223333", Some(f64::NAN)),
            Err(PromptParseError::InvalidAmount)
        ));
    }

    #[test]
    fn test_encode_rejects_bad_length_field() {
        let tags = vec![TlvTag {
            id: "00".to_string(),
            value: "ab".to_string(),
            sub_tags: None,
            length: 100,
        }];
        assert!(matches!(encode(&tags), Err(PromptParseError::InvalidTlv)));

        let tags = vec![TlvTag {
            id: "00".to_string(),
            value: "ab".to_string(),
            sub_tags: None,
            length: 5,
        }];
        assert!(matches!(encode(&tags), Err(PromptParseError::InvalidTlv)));
    }

    #[test]
    fn test_with_crc_tag_three_digit_id() {
        assert!(matches!(
            with_crc_tag("000201", "063", true),
            Err(PromptParseError::InvalidTlv)
        ));
    }

    #[test]
    fn test_validate_amount_not_a_number_returns_none() {
        let any_id_payloads = [
            (
                "12abc",
                "00020101021229370016A000000677010111011300668122233335303764540512abc5802TH63045CCB",
            ),
            (
                "abc",
                "00020101021229370016A0000006770101110113006681222333353037645403abc5802TH6304E437",
            ),
        ];
        for (amount, expected) in any_id_payloads {
            let payload = any_id_payload_with_amount(amount);
            assert_eq!(payload, expected);
            assert!(validate::any_id(&payload).is_none(), "{amount:?}");
        }

        let bill_payloads = [
            (
                "12abc",
                "00020101021230470016A00000067701011201150999999999999990204REF15303764540512abc5802TH6304A4F7",
            ),
            (
                "abc",
                "00020101021230470016A00000067701011201150999999999999990204REF153037645403abc5802TH63042769",
            ),
        ];
        for (amount, expected) in bill_payloads {
            let payload = bill_payload_with_amount(amount);
            assert_eq!(payload, expected);
            assert!(validate::bill_payment(&payload).is_none(), "{amount:?}");
        }
    }

    #[test]
    fn test_any_id_target_wrong_format_for_proxy_type() {
        let cases = [
            (ProxyType::NatId, ""),
            (ProxyType::NatId, "123456789012"),
            (ProxyType::NatId, "123456789012a"),
            (ProxyType::EWalletId, "1234567890123"),
            (ProxyType::BankAcc, ""),
            (ProxyType::BankAcc, "123-456"),
        ];
        for (proxy_type, target) in cases {
            assert!(
                matches!(
                    proxy(proxy_type, target),
                    Err(PromptParseError::InvalidTarget)
                ),
                "{proxy_type:?} {target:?}"
            );
        }
    }

    #[test]
    fn test_true_money_mobile_no_not_10_digits_from_0() {
        for mobile_no in ["080111111", "08011111111", "66801111111", "1801111111"] {
            assert!(
                matches!(
                    true_money_with_mobile_no(mobile_no),
                    Err(PromptParseError::InvalidMobileNumber)
                ),
                "{mobile_no:?}"
            );
        }
    }

    #[test]
    fn test_any_id_amount_rounding_to_zero() {
        assert!(matches!(
            msisdn("0812223333", Some(0.004)),
            Err(PromptParseError::InvalidAmount)
        ));
    }

    #[test]
    fn test_bot_barcode_ref2_with_carriage_return() {
        assert!(matches!(
            bot_barcode_with_ref2("670429\r"),
            Err(PromptParseError::InvalidBarcode)
        ));
    }

    #[test]
    fn test_parse_barcode_zero_amount_with_leading_zeros() {
        for amount in ["00", "000"] {
            assert_eq!(
                barcode_with_amount(amount).unwrap().amount,
                None,
                "{amount:?}"
            );
        }
    }

    #[test]
    fn test_validate_crc_mixed_case() {
        let payload = "00020101021129370016A0000006770101110113006681222333353037645802TH63041Dcf";
        assert!(!parse(payload, false, true).unwrap().validate("63"));
    }

    #[test]
    fn test_validate_any_id_msisdn_target_with_non_digit_is_kept() {
        let data = validate::any_id(&msisdn_payload("006681222333a")).unwrap();
        assert_eq!(data.target, "006681222333a");
    }
}
