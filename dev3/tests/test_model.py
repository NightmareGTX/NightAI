import unittest

try:
    import torch
    from dev3.model import DEV3Config, DEV3Model
except ImportError:
    torch = None


@unittest.skipIf(torch is None, "PyTorch is not installed")
class ModelTests(unittest.TestCase):
    def test_logits_shape(self):
        config = DEV3Config(vocab_size=259, max_seq_len=16, d_model=32, n_heads=4, n_layers=2, dropout=0.0)
        model = DEV3Model(config)
        tokens = torch.randint(0, config.vocab_size, (2, 12))
        self.assertEqual(tuple(model(tokens).shape), (2, 12, config.vocab_size))

    def test_rejects_too_long_sequence(self):
        config = DEV3Config(max_seq_len=8, d_model=32, n_heads=4, n_layers=1)
        model = DEV3Model(config)
        with self.assertRaises(ValueError):
            model(torch.zeros((1, 9), dtype=torch.long))


if __name__ == "__main__":
    unittest.main()
