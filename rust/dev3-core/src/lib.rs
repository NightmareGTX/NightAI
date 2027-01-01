//! Shared, dependency-free Rust foundations for DEV 3.0.
//!
//! This crate currently provides the same reversible UTF-8 byte-tokenizer
//! baseline as dev3/tokenizer.py. It is not a trained language model and
//! does not perform neural-network inference.

pub const PAD_ID: u32 = 256;
pub const BOS_ID: u32 = 257;
pub const EOS_ID: u32 = 258;
pub const VOCAB_SIZE: usize = 259;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenizerError {
    UnknownToken(u32),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ByteTokenizer;

impl ByteTokenizer {
    pub const fn vocab_size(&self) -> usize {
        VOCAB_SIZE
    }

    /// Encodes UTF-8 bytes, optionally adding BOS and EOS markers.
    pub fn encode(&self, text: &str, add_special_tokens: bool) -> Vec<u32> {
        let mut ids = Vec::with_capacity(text.len() + if add_special_tokens { 2 } else { 0 });
        if add_special_tokens {
            ids.push(BOS_ID);
        }
        ids.extend(text.as_bytes().iter().map(|byte| u32::from(*byte)));
        if add_special_tokens {
            ids.push(EOS_ID);
        }
        ids
    }

    /// Decodes byte IDs. Special tokens are skipped by default, matching Python.
    pub fn decode(
        &self,
        ids: &[u32],
        skip_special_tokens: bool,
    ) -> Result<String, TokenizerError> {
        let mut bytes = Vec::with_capacity(ids.len());
        for &id in ids {
            match id {
                0..=255 => bytes.push(id as u8),
                PAD_ID | BOS_ID | EOS_ID if skip_special_tokens => {}
                other => return Err(TokenizerError::UnknownToken(other)),
            }
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_arabic_and_english() {
        let tokenizer = ByteTokenizer;
        let input = "مرحبا DEV 3.0";
        let ids = tokenizer.encode(input, true);
        assert_eq!(ids.first(), Some(&BOS_ID));
        assert_eq!(ids.last(), Some(&EOS_ID));
        assert_eq!(tokenizer.decode(&ids, true).unwrap(), input);
    }

    #[test]
    fn raw_encoding_matches_utf8_bytes() {
        let tokenizer = ByteTokenizer;
        let input = "NightAI";
        let ids = tokenizer.encode(input, false);
        assert_eq!(ids, input.as_bytes().iter().map(|b| u32::from(*b)).collect::<Vec<_>>());
    }

    #[test]
    fn special_tokens_can_be_preserved_as_an_error() {
        let tokenizer = ByteTokenizer;
        assert_eq!(
            tokenizer.decode(&[BOS_ID], false),
            Err(TokenizerError::UnknownToken(BOS_ID))
        );
    }

    #[test]
    fn unknown_ids_are_rejected() {
        let tokenizer = ByteTokenizer;
        assert_eq!(
            tokenizer.decode(&[999], true),
            Err(TokenizerError::UnknownToken(999))
        );
    }

    #[test]
    fn vocabulary_size_matches_python_baseline() {
        assert_eq!(ByteTokenizer.vocab_size(), 259);
    }
}
