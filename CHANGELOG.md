# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2026-12-05

Synced with [maythiwat/promptparse](https://github.com/maythiwat/promptparse) v1.7.1. Valid input gives the same output as the original. Invalid input is rejected with an error or `None`.

### Breaking
- `encode` and `with_crc_tag` return `Result<String, PromptParseError>`. A tag ID that is not numeric, a tag length outside 1 to 99 and a tag length that does not match its value are rejected with `InvalidTlv`
- `generate::true_money`, `generate::slip_verify`, `generate::true_money_slip_verify` and `generate::bot_barcode` return `Result<String>`
- Generators reject NaN, infinite and negative amounts, amounts longer than 13 characters and amounts that round to `0.00` with `InvalidAmount`
- Generators reject empty required fields with `MissingRequiredField`
- `generate::any_id` takes a mobile number of 10 digits starting with `0` or 11 digits starting with `66`, and `generate::true_money` takes 10 digits starting with `0`. Anything else is rejected with `InvalidMobileNumber`
- `generate::any_id` takes a National ID of 13 digits, an E-Wallet ID of 15 digits and a bank account of digits only. Anything else is rejected with the new `InvalidTarget` error
- `generate::bot_barcode` rejects a carriage return inside `biller_id`, `ref1` or `ref2` with `InvalidBarcode`
- `decode` rejects malformed TLV strings with `InvalidTlv`. A tag ID or length that is not two digits, a zero length and a length that runs past the end of the string are all rejected
- `validate::any_id` and `validate::bill_payment` return `None` when the amount tag is not a plain decimal number
- `BotBarcode::from_string` needs exactly four fields and a digits only amount field. A zero amount is read as no amount
- `crc16_xmodem` takes `impl AsRef<[u8]>`. Calls that pass `&Cow<str>` or `&Box<str>` need `.as_ref()`
- `PromptParseError` is `#[non_exhaustive]`

### Changed
- TLV lengths are counted in Unicode characters (code points), as defined in EMVCo Merchant-Presented QR Specification v1.1 section 4.4. This applies to `decode`, `tag` and `TlvTag::new`
- `crc16_xmodem` accepts a string or a byte slice
- Generators leave out an amount of `0` and empty `ref2`, `ref3` and `message` values, as the original does
- Amounts are rounded like `toFixed(2)` in the original, so an exact tie such as `0.125` becomes `0.13`
- `BotBarcode` writes the amount in whole satang
- `get_tag` treats an empty sub-tag ID as no sub-tag, as the original does
- `EmvCoQr::validate` accepts the CRC in upper case or lower case

### Fixed
- `decode` and `parse` no longer panic on payloads that contain multi-byte characters
- `parse` in strict mode rejects a payload whose last tag is not a 4 character CRC
- `parse` no longer attaches sub-tags when a tag value is not a valid TLV template
- `encode_tag81` encodes characters outside the Basic Multilingual Plane as UTF-16 surrogate pairs
- `BotBarcode` no longer drops a satang when the amount is not exact in binary, for example `1.15`

## [1.2.0] - 2026-06-11

### Added
- Added PromptPay AnyID validator
- Added PromptPay Bill Payment validator

## [1.1.0] - 2025-12-15

### Added
- Implement auto fix bad CRC for slip verify validator
- Added BCEL OneProof validator

## [1.0.1] - 2025-09-08

### Documentation
- Updated README keywords to include `"truemoney"` and remove `"qr"` for better search relevance

## [1.0.0] - 2025-09-07

### Added
- Initial Rust port of [maythiwat/promptparse](https://github.com/maythiwat/promptparse) v1.4.0
- Complete feature parity with TypeScript implementation
- **Parse** - PromptPay & EMVCo QR Code data strings into structs
- **Generate** - QR Code data from templates:
    - PromptPay AnyID (mobile number, National ID, Tax ID)
    - PromptPay Bill Payment with references
    - TrueMoney Wallet QR codes with messages
    - Slip Verify QR codes (Mini-QR for transaction verification)
    - BOT Barcode generation and conversion
- **Validate** - Checksum validation and data structure verification
- **Convert** - BOT Barcode to PromptPay QR Tag 30 conversion
- Comprehensive error handling with `PromptParseError`
- Full test suite ported from original implementation
- Extensive documentation and examples

### Technical Details
- Zero external dependencies
- Memory-safe implementation with Rust's ownership model
- Type-safe API with compile-time guarantees
- Cross-platform compatibility
- Performance optimizations over original implementation

### Documentation
- Complete README with usage examples
- Inline API documentation
- Working examples in `examples/` directory
- Proper attribution to original TypeScript library

## Original TypeScript Implementation

This Rust port is based on [promptparse](https://github.com/maythiwat/promptparse) by Maythiwat Chomchuen.

### Original Features Ported
- All QR code parsing and generation functionality
- All validation and verification features
- All test cases and expected behaviors
- Complete API compatibility (adapted for Rust idioms)

### Rust-Specific Improvements
- Compile-time type safety
- Memory safety guarantees
- Better error handling with `Result<T, E>`
- Zero-cost abstractions
- No runtime dependencies