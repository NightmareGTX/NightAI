# DEV 3.0 — Model research workspace

DEV 3.0 is the original bilingual Arabic/English language-model research project for NightAI.

## Current status

This repository contains the initial project specification and a small, inspectable Transformer implementation. It does **not** contain trained weights, a finished tokenizer vocabulary, a dataset, or a production inference service. Do not describe it as a trained assistant yet.

## Device plan

- Windows 10 32-bit / 4 GB RAM: use the lightweight web interface; do not run large-model training locally.
- Android: use the responsive web interface.
- Training and large-model inference: run on a suitable remote GPU server when one is available.

The device requirements apply to accessing the website, not to training a large model on those devices.

## Architecture

- Decoder-only Transformer language model.
- Byte-level UTF-8 tokenizer baseline (256 byte values plus reserved special tokens); this is a functional baseline, not the final optimized multilingual tokenizer.
- Configurable model dimensions and context length.
- No pretrained weights are loaded.

## Development stages

1. Validate tokenizer round-trips for Arabic and English.
2. Collect and document rights for a high-quality, balanced bilingual corpus.
3. Run data cleaning, deduplication, filtering, and train/validation splitting.
4. Train from random initialization on appropriate GPU hardware.
5. Instruction-tune only with data that has documented usage rights.
6. Evaluate factuality, Arabic dialect coverage, English quality, safety, and regressions.
7. Only then connect a versioned inference endpoint to NightAI.

## Local environment

The Python model code is for research on a supported Python/PyTorch environment. Current PyTorch builds generally do not support 32-bit Windows. The website itself remains static and works in modern mobile and desktop browsers.

Install dependencies in a suitable 64-bit Python environment:

```bash
python -m pip install -r requirements.txt
python -m unittest discover -s tests
```

No API keys belong in this directory or in Git.
