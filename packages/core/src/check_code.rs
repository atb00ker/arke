use sha2::{Digest, Sha256};

const GROUPS: usize = 6;

/// Six groups of five digits that two people can compare over the phone, to know that they hold
/// the same public text. About 100 bits, the length Signal uses for one person's safety number.
pub(crate) fn check_code(text: &str) -> String {
    Sha256::digest(text)
        .as_chunks::<5>()
        .0
        .iter()
        .take(GROUPS)
        .map(|chunk| {
            let number = chunk
                .iter()
                .fold(0_u64, |number, byte| number << 8 | u64::from(*byte));
            format!("{:05}", number % 100_000)
        })
        .collect::<Vec<_>>()
        .join(" ")
}
