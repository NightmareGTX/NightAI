# DEV 3.0 Rust foundation

This workspace provides the first runnable DEV 3.0 language-model baseline and
shared Rust foundation for future Windows and Android clients.

## Current model: byte-level bigram baseline

`dev3-core` contains:
- A reversible UTF-8 byte tokenizer (0–255; PAD=256, BOS=257, EOS=258).
- A trainable statistical bigram language model that learns next-byte transition
  counts from a local text corpus.
- A compact checkpoint format, command-line trainer, greedy generation, seeded frequency sampling, and checkpoint inspection.
- Independent training sequences per non-empty corpus line, avoiding accidental transitions between adjacent documents.
- Unit tests for Arabic/English tokenization and basic model learning.

This is a real but very small statistical language model. It is **not** a
Transformer, not a high-quality chatbot, and not comparable to Claude Sonnet.
Its output quality is limited by the simple one-byte context model. The Python
Transformer research code remains separate and unchanged.

## Train

Install Rust, then from the repository root:

```bash
cargo test --workspace
cargo run -p dev3-core --release -- train dev3/data/corpus.txt dev3-model.dev3
cargo run -p dev3-core --release -- generate dev3-model.dev3 "مرحبا" 120
cargo run -p dev3-core --release -- sample dev3-model.dev3 "مرحبا" 120 42
cargo run -p dev3-core --release -- inspect dev3-model.dev3
```

To verify the pipeline first, use the small original bilingual example at `rust/examples/sample-corpus.txt`. It is only a smoke-test corpus and will not produce useful conversational quality. For real experiments, create `dev3/data/corpus.txt` yourself using text you wrote or data whose
license explicitly permits this use. Include Arabic and English examples.
Do not add private conversations, personal information, or copyrighted books
without permission. The repository intentionally does not ship a training
corpus or trained checkpoint.

## Windows 32-bit and 64-bit

GitHub Actions builds both:
- `i686-pc-windows-msvc` (32-bit)
- `x86_64-pc-windows-msvc` (64-bit)

Open the successful **DEV 3.0 Rust Core** workflow run and download the
`dev3-windows-x86-32` or `dev3-windows-x86-64` artifact. These are CLI
prototypes, not desktop GUI installers.

## DEV Studio desktop app

The `dev3-studio` crate is a lightweight native Win32 workbench. It provides
fields for a UTF-8 corpus path, checkpoint path, and prompt, plus buttons to
train, generate a sampled continuation, and inspect a saved checkpoint. It
uses the same `dev3-core` code as the command-line tool.

Download the `dev3-studio-windows-x86-32` artifact for 32-bit Windows 10 or
`dev3-studio-windows-x86-64` for 64-bit Windows 10 from a successful Actions
run. These are CI build artifacts, not permanent GitHub Releases. The app
currently operates on local files; it does not synchronize edits or provide a
live shared coding session.

## Android

The Rust crate is platform-neutral and uses only the standard library, but an
Android APK is not produced yet. Android packaging needs an Android NDK,
target configuration, and an app shell. Windows builds do not prove Android
build compatibility.

## Limitations

- No neural Transformer inference in Rust yet.
- No production desktop UI or Android app yet.
- No pretrained or large trained weights.
- This tiny baseline is intended to verify the end-to-end train/save/load/
  generate workflow on modest hardware, not to imitate a frontier assistant.
- Sampling is based on observed byte transition counts; it does not add
  semantic understanding or long-range context.
