use std::error::Error;

use l_08_result::chain::{DecodeError, ProfileError, decode_nickname, load_profile};

#[test]
fn decode_visible_ascii_is_ok() {
    assert_eq!(
        decode_nickname(b"Neo_42!"),
        Ok(String::from("Neo_42!")),
        "видимый ASCII превращается в строку как есть"
    );
}

#[test]
fn decode_accepts_range_bounds() {
    assert_eq!(
        decode_nickname(&[0x21, 0x7E]),
        Ok(String::from("!~")),
        "0x21 и 0x7E входят в допустимый диапазон"
    );
}

#[test]
fn decode_empty_is_empty_error() {
    assert_eq!(
        decode_nickname(b""),
        Err(DecodeError::Empty),
        "пустой вход это Empty"
    );
}

#[test]
fn decode_reports_first_bad_byte() {
    assert_eq!(
        decode_nickname(b"ab cd\x01"),
        Err(DecodeError::BadByte(b' ')),
        "пробел (0x20) не видимый символ, и он встречается раньше 0x01"
    );
    assert_eq!(
        decode_nickname(&[b'x', 0x7F]),
        Err(DecodeError::BadByte(0x7F)),
        "0x7F за верхней границей"
    );
}

#[test]
fn decode_rejects_non_ascii_utf8() {
    assert!(
        matches!(
            decode_nickname("ё".as_bytes()),
            Err(DecodeError::BadByte(_))
        ),
        "байты кириллицы вне видимого ASCII"
    );
}

#[test]
fn bad_byte_display_contains_the_byte_as_number() {
    let text = DecodeError::BadByte(7).to_string();
    assert!(
        text.contains('7'),
        "в тексте BadByte(7) должно быть число 7, а сейчас: {text}"
    );
}

#[test]
fn empty_display_is_not_blank() {
    assert!(
        !DecodeError::Empty.to_string().trim().is_empty(),
        "у Empty должен быть человекочитаемый текст"
    );
}

#[test]
fn load_profile_returns_nickname_on_success() {
    assert_eq!(
        load_profile("alice", b"Alice").ok(),
        Some(String::from("Alice")),
        "при успехе load_profile отдаёт никнейм"
    );
}

#[test]
fn load_profile_keeps_username_and_cause() {
    let err = load_profile("bob", &[0x00]).expect_err("байт 0x00 должен дать ошибку");
    assert_eq!(err.username, "bob", "ProfileError хранит имя пользователя");
    assert_eq!(err.cause, DecodeError::BadByte(0x00), "причина не теряется");
}

#[test]
fn profile_display_contains_username() {
    let err = ProfileError {
        username: String::from("carol"),
        cause: DecodeError::Empty,
    };
    let text = err.to_string();
    assert!(
        text.contains("carol"),
        "текст ProfileError должен содержать username, а сейчас: {text}"
    );
}

#[test]
fn source_chain_goes_profile_then_decode_then_ends() {
    let err = load_profile("dave", b"").expect_err("пустой вход должен дать ошибку");
    let top: &dyn Error = &err;

    let cause = top
        .source()
        .expect("у ProfileError должна быть причина в source()");
    let decode = cause
        .downcast_ref::<DecodeError>()
        .expect("причина в source() должна быть именно DecodeError");
    assert_eq!(
        decode,
        &DecodeError::Empty,
        "в цепочке лежит исходная ошибка"
    );
    assert!(
        cause.source().is_none(),
        "глубже DecodeError цепочка должна заканчиваться"
    );
}
