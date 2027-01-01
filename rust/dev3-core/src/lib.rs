//! Shared, dependency-free Rust foundations for DEV 3.0.
//!
//! Shared UTF-8 tokenizer and a tiny trainable byte-level bigram language model.
//! The bigram model is a genuine statistical baseline, not a Transformer or
//! a frontier-grade conversational model.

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

/// A compact next-byte bigram language model. It learns transition counts from
/// a user-provided text corpus and can generate continuations. This is a
/// deliberately small baseline, not a neural Transformer.
#[derive(Clone)]
pub struct BigramModel {
    counts: Vec<u32>,
}

impl Default for BigramModel {
    fn default() -> Self {
        Self { counts: vec![0; VOCAB_SIZE * VOCAB_SIZE] }
    }
}

impl BigramModel {
    pub fn train_text(&mut self, text: &str) {
        let tokenizer = ByteTokenizer;
        // Treat each non-empty line as an independent sequence.
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let mut ids = tokenizer.encode(line, false);
            ids.insert(0, BOS_ID);
            ids.push(EOS_ID);
            for pair in ids.windows(2) {
                let index = pair[0] as usize * VOCAB_SIZE + pair[1] as usize;
                self.counts[index] = self.counts[index].saturating_add(1);
            }
        }
    }

    pub fn observed_transitions(&self) -> u64 {
        self.counts.iter().map(|&n| u64::from(n)).sum()
    }

    /// Greedy generation is deterministic and intended for baseline testing.
    pub fn generate(&self, prompt: &str, max_tokens: usize) -> String {
        let tokenizer = ByteTokenizer;
        let prompt_ids = tokenizer.encode(prompt, false);
        let mut previous = prompt_ids.last().copied().unwrap_or(BOS_ID) as usize;
        let mut output = Vec::with_capacity(max_tokens);
        for _ in 0..max_tokens {
            let row = &self.counts[previous * VOCAB_SIZE..(previous + 1) * VOCAB_SIZE];
            let Some((next, count)) = row.iter().enumerate().max_by_key(|(_, count)| *count) else {
                break;
            };
            if *count == 0 || next == EOS_ID as usize || next == PAD_ID as usize || next == BOS_ID as usize {
                break;
            }
            if next > 255 { break; }
            output.push(next as u32);
            previous = next;
        }
        tokenizer.decode(&output, true).unwrap_or_default()
    }

    /// Reproducible frequency-weighted sampling with a small deterministic PRNG.
    pub fn generate_sampled(&self, prompt: &str, max_tokens: usize, seed: u64) -> String {
        let tokenizer = ByteTokenizer;
        let prompt_ids = tokenizer.encode(prompt, false);
        let mut previous = prompt_ids.last().copied().unwrap_or(BOS_ID) as usize;
        let mut state = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        let mut output = Vec::with_capacity(max_tokens);
        for _ in 0..max_tokens {
            let row = &self.counts[previous * VOCAB_SIZE..(previous + 1) * VOCAB_SIZE];
            let total: u64 = row.iter().map(|&n| u64::from(n)).sum();
            if total == 0 { break; }
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let mut ticket = state % total;
            let mut selected = None;
            for (id, &count) in row.iter().enumerate() {
                if u64::from(count) > ticket { selected = Some(id); break; }
                ticket -= u64::from(count);
            }
            let Some(next) = selected else { break; };
            if next == EOS_ID as usize || next == PAD_ID as usize || next == BOS_ID as usize || next > 255 { break; }
            output.push(next as u32);
            previous = next;
        }
        tokenizer.decode(&output, true).unwrap_or_default()
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let temporary = path.with_extension("dev3.tmp");
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(b"DEV3BG01")?;
        for count in &self.counts {
            file.write_all(&count.to_le_bytes())?;
        }
        file.flush()?;
        file.sync_all()?;
        std::fs::rename(temporary, path)
    }

    pub fn load(path: &std::path::Path) -> std::io::Result<Self> {
        use std::io::Read;
        let mut file = std::fs::File::open(path)?;
        let mut magic = [0u8; 8];
        file.read_exact(&mut magic)?;
        if &magic != b"DEV3BG01" {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not a DEV3 bigram checkpoint"));
        }
        let mut counts = vec![0u32; VOCAB_SIZE * VOCAB_SIZE];
        for count in &mut counts {
            let mut bytes = [0u8; 4];
            file.read_exact(&mut bytes)?;
            *count = u32::from_le_bytes(bytes);
        }
        let mut extra = [0u8; 1];
        if file.read(&mut extra)? != 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "checkpoint has trailing data"));
        }
        Ok(Self { counts })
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
    fn bigram_model_learns_and_generates_a_seen_continuation() {
        let mut model = BigramModel::default();
        model.train_text("hello!");
        assert!(model.observed_transitions() > 0);
        assert_eq!(model.generate("hell", 4), "o!");
    }

    #[test]
    fn training_lines_are_independent() {
        let mut model = BigramModel::default();
        model.train_text("ab\\ncd");
        assert_eq!(model.counts[(b'b' as usize) * VOCAB_SIZE + (b'c' as usize)], 0);
    }

    #[test]
    fn sampled_generation_is_reproducible() {
        let mut model = BigramModel::default();
        model.train_text("hello!\\nhello?");
        assert_eq!(model.generate_sampled("hell", 4, 1234), model.generate_sampled("hell", 4, 1234));
    }

    #[test]
    fn vocabulary_size_matches_python_baseline() {
        assert_eq!(ByteTokenizer.vocab_size(), 259);
    }
}
