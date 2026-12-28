#!/usr/bin/env python3
import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("merge_style_ir", ROOT / "tools" / "merge-style-ir-v2.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

class MergeStyleIRTests(unittest.TestCase):
    def write(self, folder, name, text):
        path = folder / name
        path.write_text(text, encoding="utf-8")
        return path

    def test_merges_node_and_property_indices_and_deduplicates_global_metadata(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            a = self.write(folder, "a.nslir", "\n".join([
                "NSL-STYLE-IR|2|1|1",
                "N|1|10|button|save|0|1",
                "P|1|background|texto|red|0|a|1",
                "C|1|0|4278190335",
                "T|0|0|0|base.primaria|#3157D5",
                "X|END|2",
            ]) + "\n")
            b = self.write(folder, "b.nslir", "\n".join([
                "NSL-STYLE-IR|2|1|1",
                "N|1|20|label|title|0|1",
                "P|1|color|texto|white|0|b|2",
                "Y|1|0|font_size|12",
                "T|0|0|0|base.primaria|#3157D5",
                "X|END|2",
            ]) + "\n")
            output = MODULE.merge([a, b]).splitlines()
            self.assertEqual(output[0], "NSL-STYLE-IR|2|2|2")
            self.assertIn("N|1|10|button|save|0|1", output)
            self.assertIn("N|2|20|label|title|1|1", output)
            self.assertIn("P|2|color|texto|white|0|b|2", output)
            self.assertIn("Y|2|1|font_size|12", output)
            self.assertEqual(output.count("T|0|0|0|base.primaria|#3157D5"), 1)
            self.assertEqual(output[-1], "X|END|3")

    def test_rejects_duplicate_element_ids(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            a = self.write(folder, "a.nslir", "\n".join([
                "NSL-STYLE-IR|2|1|0", "N|1|10|button|a|0|0", "X|END|0"
            ]) + "\n")
            b = self.write(folder, "b.nslir", "\n".join([
                "NSL-STYLE-IR|2|1|0", "N|1|10|label|b|0|0", "X|END|0"
            ]) + "\n")
            with self.assertRaisesRegex(ValueError, "duplicado"):
                MODULE.merge([a, b])

    def test_rejects_invalid_footer_count(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            a = self.write(folder, "bad.nslir", "\n".join([
                "NSL-STYLE-IR|2|0|0", "X|END|1"
            ]) + "\n")
            with self.assertRaisesRegex(ValueError, "contagem"):
                MODULE.merge([a])

if __name__ == "__main__":
    unittest.main()
