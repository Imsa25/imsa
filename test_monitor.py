"""Tests hors ligne du suivi des catalogues."""
import io
import json
import unittest
from unittest.mock import patch
from urllib.error import HTTPError

import monitor


class Catalogues(unittest.TestCase):
    def setUp(self):
        self.source = {"id": "fr.imsa.aniverse", "baseURL": "https://example.org"}

    def test_routes(self):
        for item in json.loads((monitor.ROOT / "index.min.json").read_text())["sources"]:
            self.assertIn(item["id"].split(".")[-1], monitor.ROUTES)

    @patch("monitor.urlopen")
    def test_empty(self, get):
        get.return_value = io.BytesIO(b'{"items":[]}')
        self.assertEqual(monitor.check(self.source), "Format à vérifier")

    @patch("monitor.urlopen")
    def test_access(self, get):
        get.side_effect = HTTPError("https://example.org", 403, "", {}, None)
        self.assertEqual(monitor.check(self.source), "Accès limité (403)")
        self.assertEqual(get.call_count, 1)

    @patch("monitor.time.sleep")
    @patch("monitor.urlopen")
    def test_retry(self, get, sleep):
        get.side_effect = [TimeoutError(), io.BytesIO(b'{"items":[{"title":"Test"}]}')]
        self.assertEqual(monitor.check(self.source), "Accessible")
        self.assertEqual(get.call_count, 2)
        sleep.assert_called_once()


if __name__ == "__main__":
    unittest.main()
