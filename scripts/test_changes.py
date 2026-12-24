import tempfile
import unittest
from pathlib import Path

import changes


class ParseEntry(unittest.TestCase):
    def test_valid_entry(self):
        entry, errors = changes.parse_entry("fr: L’app démarre plus vite.\nen: The app starts faster.\n")
        self.assertEqual(errors, [])
        self.assertEqual(entry["fr"], "L’app démarre plus vite.")

    def test_missing_and_extra_lines(self):
        _, errors = changes.parse_entry("fr: Bonjour.\nde: Hallo.\n")
        self.assertIn("ligne « en: » absente", errors)
        self.assertTrue(any("inattendue" in e for e in errors))

    def test_duplicate_and_empty(self):
        _, errors = changes.parse_entry("fr: Un.\nfr: Deux.\nen:\n")
        self.assertIn("ligne « fr: » en double", errors)
        self.assertIn("ligne « en: » vide", errors)
        self.assertNotIn("ligne « en: » absente", errors)

    def test_straight_apostrophe_in_french(self):
        _, errors = changes.parse_entry("fr: L'app.\nen: The app's start.\n")
        self.assertEqual(errors, ["apostrophe droite dans la ligne « fr: », utiliser ’"])


class Check(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        (self.dir / "README.md").write_text("pas une entrée\n", encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def test_titles_that_need_an_entry(self):
        for title in ("feat(app): x", "fix(app): x", "perf(app): x", "feat(interface): x", "fix(interface): x", "fix(app)!: x"):
            self.assertTrue(changes.requires_entry(title), title)
        for title in ("docs(app): x", "build(deps): x", "refactor(interface): x", "feat(site): x", "ci(ci): x"):
            self.assertFalse(changes.requires_entry(title), title)

    def test_pr_without_entry_fails(self):
        problems = changes.check("fix(app): x", ["src/main.rs", "changes/README.md"], self.dir)
        self.assertEqual(len(problems), 1)

    def test_pr_with_entry_passes(self):
        (self.dir / "x.md").write_text("fr: Corrigé.\nen: Fixed.\n", encoding="utf-8")
        self.assertEqual(changes.check("fix(app): x", ["changes/x.md"], self.dir), [])

    def test_invalid_file_fails_any_pr(self):
        (self.dir / "x.md").write_text("fr: Corrigé.\n", encoding="utf-8")
        self.assertEqual(changes.check("docs(app): x", [], self.dir), ["x.md : ligne « en: » absente"])


class Unpublished(unittest.TestCase):
    def test_entries_of_the_previous_version_are_left_out(self):
        paths = [Path("changes/ancien.md"), Path("changes/nouveau.md")]
        self.assertEqual(changes.unpublished(paths, {"README.md", "ancien.md"}), [paths[1]])


class RenderNotes(unittest.TestCase):
    def test_sections_and_site_commits_excluded(self):
        text = changes.render_notes(
            [{"fr": "Plus rapide.", "en": "Faster."}],
            ["perf(app): démarrage (#9)", "feat(site): page d'accueil (#8)", "docs(app): guide (#7)"],
        )
        self.assertIn("## En bref\n\n- Plus rapide.", text)
        self.assertIn("## In short\n\n- Faster.", text)
        self.assertIn("- perf(app): démarrage (#9)", text)
        self.assertNotIn("site", text)

    def test_no_entries_keeps_commits_only(self):
        text = changes.render_notes([], ["docs(app): guide (#7)"])
        self.assertNotIn("En bref", text)
        self.assertIn("## Commits", text)


if __name__ == "__main__":
    unittest.main()
