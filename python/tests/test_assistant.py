# Copyright (c) 2026 Kevin J. Rice
"""Check assistant metadata through package resources and the documented checker."""

import importlib.resources
import importlib.util
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class AssistantTests(unittest.TestCase):
    """Given assistant metadata, check installed access and executable contracts."""

    def test_package_resource(self) -> None:
        """Given an installed package, its assistant resource equals the documentation."""
        resource = importlib.resources.files("pyrmathgum").joinpath("assistant.json")
        self.assertEqual(
            resource.read_bytes(), (ROOT / "docs/assistant/functions.json").read_bytes()
        )

    def test_examples_and_search(self) -> None:
        """Given examples and questions, calls agree and searches rank the target in three."""
        spec = importlib.util.spec_from_file_location(
            "check_assistant",
            ROOT / "tools/check_assistant.py",
        )
        self.assertIsNotNone(spec)
        self.assertIsNotNone(spec.loader)
        checker = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(checker)
        package = __import__("pyrmathgum")
        functions = checker.public(package)
        data = json.loads((ROOT / checker.DATA).read_text(encoding="utf-8"))
        questions = [
            line.split("\t")
            for line in (ROOT / checker.QUESTIONS).read_text(encoding="utf-8").splitlines()
        ]
        assert checker.check(data, questions, functions) == []
        assert checker.self_test(data, questions, functions) == []


if __name__ == "__main__":
    unittest.main()
