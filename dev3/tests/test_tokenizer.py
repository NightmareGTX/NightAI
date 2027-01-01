import unittest

from dev3.tokenizer import ByteTokenizer


class TokenizerTests(unittest.TestCase):
    def test_arabic_and_english_round_trip(self):
        tokenizer = ByteTokenizer()
        text = "مرحباً NightAI — hello!"
        self.assertEqual(tokenizer.decode(tokenizer.encode(text)), text)

    def test_empty_text(self):
        tokenizer = ByteTokenizer()
        self.assertEqual(tokenizer.decode(tokenizer.encode("")), "")


if __name__ == "__main__":
    unittest.main()
