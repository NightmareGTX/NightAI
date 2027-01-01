# DEV 3.0 Rust foundation

This workspace is the beginning of the shared Rust layer for Windows and Android.
The first crate, `dev3-core`, implements the same reversible UTF-8 byte-tokenizer
baseline as `dev3/tokenizer.py` (IDs 0–255 for bytes, 256 PAD, 257 BOS, 258 EOS).

## Verify

Install a Rust toolchain, then run from the repository root:

```bash
cargo test --workspace
```

The crate uses only the Rust standard library and contains tests for Arabic and
English round-tripping, raw UTF-8 encoding, special-token handling, and vocabulary
compatibility.

## Scope and limitations

- This is shared project infrastructure, not a trained model.
- No weights, neural-network inference engine, mobile app, or desktop GUI are
  included yet.
- The existing Python/PyTorch research implementation remains unchanged.
- Next steps: define a stable model/checkpoint format, add a tested inference
  backend with platform-compatible dependencies, then build thin Windows and
  Android shells around the shared core.
- Windows 10 32-bit compatibility must be checked against the selected Rust
  toolchain and every native dependency before promising a build.
