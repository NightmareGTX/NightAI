"""Simple reversible UTF-8 byte tokenizer baseline for DEV 3.0."""
from __future__ import annotations

PAD_ID = 256
BOS_ID = 257
EOS_ID = 258
VOCAB_SIZE = 259


class ByteTokenizer:
    """A reversible baseline tokenizer; not a quality-optimized BPE tokenizer."""

    vocab_size = VOCAB_SIZE

    def encode(self, text: str, add_special_tokens: bool = True) -> list[int]:
        if not isinstance(text, str):
            raise TypeError("text must be a string")
        ids = list(text.encode("utf-8"))
        return ([BOS_ID] + ids + [EOS_ID]) if add_special_tokens else ids

    def decode(self, ids: list[int], skip_special_tokens: bool = True) -> str:
        raw = bytearray()
        for token_id in ids:
            if 0 <= token_id <= 255:
                raw.append(token_id)
            elif token_id in (PAD_ID, BOS_ID, EOS_ID) and skip_special_tokens:
                continue
            else:
                raise ValueError(f"unknown token id: {token_id}")
        return raw.decode("utf-8", errors="replace")
