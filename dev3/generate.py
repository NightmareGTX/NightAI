"""Sample text from a trained DEV 3.0 baseline checkpoint."""
from __future__ import annotations

import argparse
import torch

from dev3.model import DEV3Config, DEV3Model
from dev3.tokenizer import ByteTokenizer


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--checkpoint", required=True)
    parser.add_argument("--prompt", default="")
    parser.add_argument("--tokens", type=int, default=120)
    parser.add_argument("--temperature", type=float, default=0.8)
    parser.add_argument("--device", choices=("auto", "cpu", "cuda"), default="auto")
    args = parser.parse_args()

    if args.tokens < 1 or args.temperature <= 0:
        raise SystemExit("tokens and temperature must be positive")
    if args.device == "cuda" and not torch.cuda.is_available():
        raise SystemExit("CUDA was requested but is not available")
    device = torch.device("cuda" if args.device == "cuda" or (args.device == "auto" and torch.cuda.is_available()) else "cpu")

    checkpoint = torch.load(args.checkpoint, map_location=device, weights_only=False)
    config = DEV3Config(**checkpoint["config"])
    model = DEV3Model(config).to(device)
    model.load_state_dict(checkpoint["model"])
    model.eval()

    tokenizer = ByteTokenizer()
    context = tokenizer.encode(args.prompt, add_special_tokens=False) or [257]
    ids = torch.tensor([context[-config.max_seq_len:]], dtype=torch.long, device=device)
    with torch.no_grad():
        for _ in range(args.tokens):
            logits = model(ids[:, -config.max_seq_len:])[:, -1, :] / args.temperature
            next_id = torch.multinomial(torch.softmax(logits, dim=-1), num_samples=1)
            ids = torch.cat((ids, next_id), dim=1)
    print(tokenizer.decode(ids[0].tolist(), skip_special_tokens=True))


if __name__ == "__main__":
    main()
