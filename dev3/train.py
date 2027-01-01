"""Train the DEV 3.0 decoder-only baseline from random initialization.

This is an educational research trainer, not a recipe for frontier-scale training.
Use only text you have permission to process.
"""
from __future__ import annotations

import argparse
import json
import math
import random
from pathlib import Path

import torch
import torch.nn.functional as F

from dev3.model import DEV3Config, DEV3Model
from dev3.tokenizer import ByteTokenizer


def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description="Train the DEV 3.0 baseline")
    p.add_argument("--data", type=Path, required=True, help="UTF-8 plain-text training corpus")
    p.add_argument("--out", type=Path, default=Path("runs/dev3"))
    p.add_argument("--steps", type=int, default=1000)
    p.add_argument("--batch-size", type=int, default=8)
    p.add_argument("--seq-len", type=int, default=128)
    p.add_argument("--d-model", type=int, default=128)
    p.add_argument("--heads", type=int, default=4)
    p.add_argument("--layers", type=int, default=4)
    p.add_argument("--dropout", type=float, default=0.1)
    p.add_argument("--lr", type=float, default=3e-4)
    p.add_argument("--eval-every", type=int, default=100)
    p.add_argument("--seed", type=int, default=42)
    p.add_argument("--device", choices=("auto", "cpu", "cuda"), default="auto")
    return p.parse_args()


def main() -> None:
    args = parse_args()
    if args.steps < 1 or args.batch_size < 1 or args.seq_len < 2:
        raise SystemExit("steps and batch-size must be positive; seq-len must be at least 2")
    if args.eval_every < 1:
        raise SystemExit("eval-every must be positive")
    if not args.data.is_file():
        raise SystemExit(f"Training file not found: {args.data}")

    random.seed(args.seed)
    torch.manual_seed(args.seed)
    if args.device == "cuda" and not torch.cuda.is_available():
        raise SystemExit("CUDA was requested but is not available")
    device = torch.device("cuda" if args.device == "cuda" or (args.device == "auto" and torch.cuda.is_available()) else "cpu")

    text = args.data.read_text(encoding="utf-8")
    tokenizer = ByteTokenizer()
    ids = torch.tensor(tokenizer.encode(text, add_special_tokens=False), dtype=torch.long)
    if ids.numel() < args.seq_len + 2:
        raise SystemExit(f"Corpus is too short ({ids.numel()} bytes); need at least seq-len + 2")

    split = max(args.seq_len + 1, int(ids.numel() * 0.9))
    split = min(split, ids.numel() - 1)
    train_ids, val_ids = ids[:split], ids[split:]
    if val_ids.numel() < args.seq_len + 1:
        val_ids = train_ids[-(args.seq_len + 1):]

    config = DEV3Config(
        vocab_size=tokenizer.vocab_size,
        max_seq_len=args.seq_len,
        d_model=args.d_model,
        n_heads=args.heads,
        n_layers=args.layers,
        dropout=args.dropout,
    )
    model = DEV3Model(config).to(device)
    optimizer = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=0.1)
    args.out.mkdir(parents=True, exist_ok=True)

    def batch(source: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor]:
        starts = torch.randint(0, source.numel() - args.seq_len - 1, (args.batch_size,))
        x = torch.stack([source[i:i + args.seq_len] for i in starts]).to(device)
        y = torch.stack([source[i + 1:i + args.seq_len + 1] for i in starts]).to(device)
        return x, y

    @torch.no_grad()
    def evaluate() -> float:
        model.eval()
        losses = []
        for _ in range(10):
            x, y = batch(val_ids)
            logits = model(x)
            losses.append(F.cross_entropy(logits.reshape(-1, config.vocab_size), y.reshape(-1)).item())
        model.train()
        return sum(losses) / len(losses)

    model.train()
    for step in range(1, args.steps + 1):
        x, y = batch(train_ids)
        logits = model(x)
        loss = F.cross_entropy(logits.reshape(-1, config.vocab_size), y.reshape(-1))
        optimizer.zero_grad(set_to_none=True)
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        optimizer.step()

        if step == 1 or step % args.eval_every == 0 or step == args.steps:
            val_loss = evaluate()
            print(f"step {step}/{args.steps} train_loss={loss.item():.4f} val_loss={val_loss:.4f} val_ppl={math.exp(min(val_loss, 20)):.2f}")

    checkpoint = {
        "model": model.state_dict(),
        "config": config.__dict__,
        "step": args.steps,
        "seed": args.seed,
        "note": "Random-initialized baseline trained only on the supplied local corpus; not a production assistant.",
    }
    target = args.out / "dev3-baseline.pt"
    torch.save(checkpoint, target)
    (args.out / "run.json").write_text(json.dumps({
        "checkpoint": str(target),
        "steps": args.steps,
        "device": str(device),
        "corpus_bytes": int(ids.numel()),
        "config": config.__dict__,
    }, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Saved checkpoint: {target}")


if __name__ == "__main__":
    main()
