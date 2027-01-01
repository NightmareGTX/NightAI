# DEV 3.0 — Original Large Language Model Research

DEV 3.0 is NightAI's independent Arabic/English language-model project. Its long-term research ambition is to develop a capable large language model, using Claude Sonnet-class systems as an aspirational evaluation reference—not as a claim of equivalent capability.

## Product goal

- Build and train DEV 3.0 as an independent model from random initialization.
- Support Arabic and English, including clear Modern Standard Arabic and useful dialect coverage.
- Develop strong conversation, instruction-following, reasoning, mathematics, and programming capabilities.
- Keep the model architecture, training data provenance, training runs, and evaluations documented.
- Serve the eventual model through a versioned inference service connected to the NightAI web interface.

DEV 3.0 must not be represented as a Claude, OpenAI, or other provider model, and must not claim Sonnet-level performance unless rigorous independent evaluations demonstrate it.

## Current status — early research prototype

This repository contains an initial project specification and a small, inspectable Transformer implementation. It does **not** contain trained weights, a finished tokenizer vocabulary, a training corpus, or a production inference service. The current model starts with random weights and is not a capable conversational assistant.

## Reality and hardware constraints

A model approaching the capabilities of leading frontier assistants requires very large, carefully licensed datasets, substantial GPU compute, engineering, evaluation, and repeated training. This is not achievable on a Windows 10 32-bit computer with 4 GB RAM or an Android phone, and no free or low-cost route to frontier-level training is guaranteed.

Those devices can access the lightweight web interface and help with project management and small experiments. Large-scale training and inference would require suitable remote compute. Do not upload secrets or private data to public repositories.

## Initial architecture

- Decoder-only Transformer language model.
- Byte-level UTF-8 tokenizer baseline (256 byte values plus reserved special tokens); this is a functional baseline, not the final optimized multilingual tokenizer.
- Configurable model dimensions and context length.
- No pretrained weights are loaded.

This prototype is a starting point for research, not the final architecture. Any architectural changes must be justified by experiments and documented.

## Development roadmap

1. **Foundation:** test the tokenizer and model implementation; add reproducible configurations and unit tests.
2. **Data governance:** identify legally usable Arabic and English data; record sources, licenses, consent restrictions, and filtering decisions.
3. **Data pipeline:** clean, deduplicate, filter, tokenize, and split data into training, validation, and test sets without leakage.
4. **Small-scale experiments:** train small models from random initialization to validate the pipeline and measure learning.
5. **Scaling research:** evaluate architecture, data quality, compute requirements, and scaling behavior before attempting larger runs.
6. **Instruction tuning:** use documented, permitted instruction data to improve dialogue and task following.
7. **Evaluation and safety:** measure Arabic and English quality, reasoning, coding, factuality, robustness, and safety; publish limitations and regression results.
8. **Deployment:** only after a trained checkpoint passes evaluation, connect a versioned inference endpoint to NightAI.

## Evaluation principle

Use public, reproducible benchmarks where licensing permits, plus carefully designed Arabic and English test sets. Compare against current systems on defined tasks. A reference to Claude Sonnet is an ambition for evaluation, not evidence that DEV 3.0 matches it.

## Local environment

The Python model code is for research on a supported Python/PyTorch environment. Current PyTorch builds generally do not support 32-bit Windows. The website itself remains static and works in modern mobile and desktop browsers.

Install dependencies in a suitable 64-bit Python environment:

```bash
python -m pip install -r requirements.txt
python -m unittest discover -s tests
```

No API keys belong in this directory or in Git.
