use std::io::{Cursor, Read, Write};

use super::*;

const PASSPHRASE: &str = "ocean-lamp-seven-gravel-tulip";
const KEY_FILE: &str = include_str!("../fixtures/key-file.txt");
const TEXT: &str = "Meet me at noon. Bring the 🗝.";

fn password() -> Password {
    Password::new(PASSPHRASE)
}

/// The fastest protection by password, to keep the tests quick.
fn by_password() -> Protection {
    Protection::Password {
        password: password(),
        effort: Effort::Faster,
    }
}

fn by_lock(key_file: &KeyFile) -> Protection {
    Protection::Locks(vec![key_file.lock()])
}

fn code<T>(result: Result<T>) -> &'static str {
    result.err().map_or("OK", |error| error.code())
}

#[test]
fn password_protects_text_and_opens_it() {
    let shared = protect_text(TEXT, &by_password()).expect("protects");
    assert!(shared.starts_with("-----BEGIN AGE ENCRYPTED FILE-----\n"));
    assert!(!shared.contains("noon"));
    assert_eq!(needed(shared.as_bytes()).expect("reads"), Needed::Password);

    assert_eq!(open_text(&shared, &password().into()).expect("opens"), TEXT);
    let wrong = Password::new("ocean-lamp-seven-gravel-tulips");
    assert_eq!(code(open_text(&shared, &wrong.into())), "WRONG_PASSWORD");
    let key_file = KeyFile::generate();
    assert_eq!(
        code(open_text(&shared, &key_file.into())),
        "PASSWORD_NEEDED"
    );
}

#[test]
fn every_locked_key_file_opens_and_no_other() {
    let (first, spare, stranger) = (
        KeyFile::generate(),
        KeyFile::generate(),
        KeyFile::generate(),
    );
    let protection = Protection::Locks(vec![first.lock(), spare.lock()]);
    let shared = protect_text(TEXT, &protection).expect("protects");
    assert_eq!(needed(shared.as_bytes()).expect("reads"), Needed::KeyFile);

    for key_file in [first, spare] {
        assert_eq!(open_text(&shared, &key_file.into()).expect("opens"), TEXT);
    }
    assert_eq!(code(open_text(&shared, &stranger.into())), "WRONG_KEY_FILE");
    assert_eq!(
        code(open_text(&shared, &password().into())),
        "KEY_FILE_NEEDED"
    );
}

#[test]
fn weak_passwords_and_missing_locks_protect_nothing() {
    for weak in [
        "",
        "password",
        "Tr0ub4dor&3",
        "liverpool2024",
        "aaaaaaaaaaaaaaaaaaaa",
    ] {
        let mut output = Vec::new();
        let protection = Protection::from(Password::new(weak));
        assert_eq!(
            code(protect(TEXT.as_bytes(), &mut output, &protection)),
            "WEAK_PASSWORD",
            "{weak}"
        );
        assert!(output.is_empty());
        assert_eq!(
            code(KeyFile::generate().export(Some(&Password::new(weak)))),
            "WEAK_PASSWORD"
        );
    }
    assert_eq!(
        code(protect_text(TEXT, &Protection::Locks(Vec::new()))),
        "LOCK_NEEDED"
    );
}

#[test]
fn generated_passwords_are_strong_and_differ() {
    let first = Password::generate();
    assert_eq!(first.expose().split('-').count(), 7);
    assert!(first.is_strong());
    assert_ne!(first.expose(), Password::generate().expose());
}

#[test]
fn the_word_list_is_complete() {
    let words: std::collections::BTreeSet<&str> = include_str!("words.txt").lines().collect();
    assert_eq!(words.len(), 2048);
    assert!(
        words
            .iter()
            .all(|word| word.len() >= 3 && word.bytes().all(|byte| byte.is_ascii_lowercase()))
    );
}

#[test]
fn a_password_typed_on_another_keyboard_opens() {
    let composed = Password::new("caf\u{e9}-lamp-seven-gravel-tulip");
    let decomposed = Password::new("cafe\u{301}-lamp-seven-gravel-tulip");
    let protection = Protection::Password {
        password: composed,
        effort: Effort::Faster,
    };
    let shared = protect_text(TEXT, &protection).expect("protects");
    assert_eq!(open_text(&shared, &decomposed.into()).expect("opens"), TEXT);
}

#[test]
fn work_above_the_limit_is_refused() {
    let protection = Protection::from(password());
    let shared = protect_text(TEXT, &protection).expect("protects");
    let secret = Secret::Password {
        password: password(),
        limit: Effort::Faster,
    };
    assert_eq!(code(open_text(&shared, &secret)), "TOO_DEMANDING");
}

#[test]
fn every_changed_or_missing_byte_is_noticed() {
    let key_file = KeyFile::generate();
    let content = vec![7; 70_000];
    let mut whole = Vec::new();
    protect(content.as_slice(), &mut whole, &by_lock(&key_file)).expect("protects");
    let secret = Secret::from(key_file);

    let mut opened = Vec::new();
    open(whole.as_slice(), &mut opened, &secret).expect("opens");
    assert_eq!(opened, content);

    // The header ends well before byte 3000, and the content has two chunks.
    let positions = (0..3000)
        .step_by(97)
        .chain((3000..whole.len()).step_by(7919));
    for position in positions {
        let mut changed = whole.clone();
        changed[position] ^= 1;
        assert!(
            open(changed.as_slice(), std::io::sink(), &secret).is_err(),
            "byte {position}"
        );
    }
    for length in [0, 10, 200, 2000, 3000, 65_000] {
        assert!(
            open(&whole[..length], std::io::sink(), &secret).is_err(),
            "length {length}"
        );
    }
    let last = whole.len() - 1;
    assert_eq!(
        code(open(&whole[..last], std::io::sink(), &secret)),
        "DAMAGED"
    );
    whole.push(0);
    assert_eq!(
        code(open(whole.as_slice(), std::io::sink(), &secret)),
        "DAMAGED"
    );
}

#[test]
fn text_survives_a_mail_program() {
    let key_file = KeyFile::generate();
    let shared = protect_text(TEXT, &by_lock(&key_file)).expect("protects");
    let secret = Secret::from(key_file);
    let mailed = format!(
        "Hi Sam,\r\n\r\n  {}\r\nSee you!",
        shared.replace('\n', "\r\n  ")
    );
    assert_eq!(open_text(&mailed, &secret).expect("opens"), TEXT);

    assert_eq!(code(open_text("Hi Sam", &secret)), "NOT_PROTECTED");
    let cut = &shared[..shared.len() / 2];
    assert_eq!(code(open_text(cut, &secret)), "DAMAGED");
    assert_eq!(code(needed(&b"Hi Sam"[..])), "NOT_PROTECTED");
}

#[test]
fn content_can_be_written_and_read_piece_by_piece() {
    let key_file = KeyFile::generate();
    let mut writer = protected_writer(Vec::new(), &by_lock(&key_file)).expect("protects");
    writer.write_all(b"Meet me ").expect("writes");
    writer.write_all(b"at noon").expect("writes");
    let protected = writer.finish().expect("finishes");

    let mut content = String::new();
    open_reader(protected.as_slice(), &key_file.into())
        .expect("opens")
        .read_to_string(&mut content)
        .expect("reads");
    assert_eq!(content, "Meet me at noon");
}

#[test]
fn key_files_are_saved_with_and_without_a_password() {
    let key_file = KeyFile::generate();
    let lock = key_file.lock();

    let plain = key_file.export(None).expect("exports");
    let parsed = KeyFile::parse(plain.expose_secret(), None).expect("parses");
    assert_eq!(parsed.lock(), lock);

    let closed = key_file.export(Some(&password())).expect("exports");
    let text = closed.expose_secret();
    assert!(!text.contains("SECRET-KEY"));
    assert_eq!(code(KeyFile::parse(text, None)), "PASSWORD_NEEDED");
    let wrong = Password::new("wrong");
    assert_eq!(code(KeyFile::parse(text, Some(&wrong))), "WRONG_PASSWORD");
    let parsed = KeyFile::parse(text, Some(&password())).expect("parses");
    assert_eq!(parsed.lock(), lock);

    for text in ["", "# only a comment", "hello", &lock.to_string()] {
        assert_eq!(code(KeyFile::parse(text, None)), "NOT_KEY_FILE", "{text}");
    }
}

#[test]
fn locks_are_shared_as_text() {
    let lock = KeyFile::generate().lock();
    let parsed: Lock = format!(" {lock}\n").parse().expect("parses");
    assert_eq!(parsed, lock);
    assert_eq!(parsed.check_code(), lock.check_code());
    assert_ne!(lock.check_code(), KeyFile::generate().lock().check_code());
    assert_eq!(code("age1pq1nonsense".parse::<Lock>()), "NOT_LOCK");
}

#[test]
fn check_codes_are_six_groups_of_digits() {
    // SHA-256("abc") starts with ba7816bf8f 01cfea4141 40de5dae22 23b00361a3 96177a9cb4 10ff61f200.
    let expected = [
        0x00ba_7816_bf8f_u64,
        0x0001_cfea_4141,
        0x0040_de5d_ae22,
        0x0023_b003_61a3,
        0x0096_177a_9cb4,
        0x0010_ff61_f200,
    ]
    .map(|number| format!("{:05}", number % 100_000))
    .join(" ");
    assert_eq!(check_code::check_code("abc"), expected);
}

#[test]
fn signatures_fit_one_content_and_one_signer() {
    let key = SigningKey::generate();
    let signer = key.verifying_key().expect("public key");
    let signature = sign(TEXT.as_bytes(), &key, "2026-12-22").expect("signs");

    let note = check(Cursor::new(TEXT), &signature, &signer).expect("fits");
    assert_eq!(note, "2026-12-22");
    assert_eq!(
        code(check(Cursor::new("Meet me at one."), &signature, &signer)),
        "CHANGED"
    );
    let other_note = signature.replace("2026-12-22", "2026-12-23");
    assert_eq!(
        code(check(Cursor::new(TEXT), &other_note, &signer)),
        "CHANGED"
    );
    let stranger = SigningKey::generate().verifying_key().expect("public key");
    assert_eq!(
        code(check(Cursor::new(TEXT), &signature, &stranger)),
        "WRONG_SIGNER"
    );
    assert_eq!(
        code(check(Cursor::new(TEXT), "hello", &signer)),
        "NOT_SIGNATURE"
    );
}

#[test]
fn notes_are_one_line() {
    let key = SigningKey::generate();
    for note in ["two\nlines", "bell\u{7}", &"a".repeat(1001)] {
        assert_eq!(code(sign(TEXT.as_bytes(), &key, note)), "INVALID_NOTE");
    }
    let signature = sign(TEXT.as_bytes(), &key, "").expect("signs");
    let signer = key.verifying_key().expect("public key");
    assert_eq!(
        check(Cursor::new(TEXT), &signature, &signer).expect("fits"),
        ""
    );
}

#[test]
fn signing_keys_are_saved_with_and_without_a_password() {
    let key = SigningKey::generate();
    let signer = key.verifying_key().expect("public key");
    for password in [None, Some(password())] {
        let text = key.export(password.as_ref()).expect("exports");
        let parsed = SigningKey::parse(text.expose_secret(), password.as_ref()).expect("parses");
        assert_eq!(parsed.verifying_key().expect("public key"), signer);
    }
    let parsed: VerifyingKey = signer.to_string().parse().expect("parses");
    assert_eq!(parsed, signer);
    assert_eq!(code(SigningKey::parse(KEY_FILE, None)), "NOT_SIGNING_KEY");
    assert_eq!(
        code("nonsense".parse::<VerifyingKey>()),
        "NOT_VERIFYING_KEY"
    );
}

#[test]
fn secrets_stay_out_of_debug_output() {
    let secrets = format!(
        "{:?} {:?} {:?} {:?}",
        password(),
        Secret::from(KeyFile::generate()),
        SigningKey::generate(),
        by_password()
    );
    assert!(!secrets.contains("ocean"));
    assert!(!secrets.contains("SECRET-KEY"));
}

/// Files made by age 1.3.2 and minisign, the reference tools of the two formats.
#[test]
fn opens_and_checks_what_the_reference_tools_made() {
    const CONTENT: &str = "Written by the reference age tool.\n";
    let by_password = include_str!("../fixtures/reference-password.age");
    let by_lock = include_str!("../fixtures/reference-lock.age");
    let key_file = KeyFile::parse(KEY_FILE, None).expect("parses");
    assert_eq!(
        open_text(by_password, &password().into()).expect("opens"),
        CONTENT
    );
    assert_eq!(
        open_text(by_lock, &key_file.into()).expect("opens"),
        CONTENT
    );

    let signer: VerifyingKey = include_str!("../fixtures/reference-signer.pub")
        .parse()
        .expect("parses");
    let note = check(
        Cursor::new("Written by the reference minisign tool.\n"),
        include_str!("../fixtures/reference.minisig"),
        &signer,
    )
    .expect("fits");
    assert_eq!(note, "a note");
}
