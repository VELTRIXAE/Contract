use soroban_sdk::xdr::{Error, StringM};

#[test]
fn xdr_strings_validate_the_decoded_byte_length() {
    let value = r"a\x62".parse::<StringM<2>>().unwrap();
    assert_eq!(Vec::<u8>::from(value), b"ab");
    assert!(matches!(
        "abc".parse::<StringM<2>>(),
        Err(Error::LengthExceedsMax)
    ));
}
