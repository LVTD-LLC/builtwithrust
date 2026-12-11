"""Jobs table migration: schema, upsert key, constraints and rollback."""
import sqlite3
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def apply(db, name):
    db.executescript((ROOT / "migrations" / name).read_text())


class JobsMigration(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        apply(self.db, "0001_init.sql")
        for migration in sorted((ROOT / "migrations").glob("*.sql")):
            if migration.name.endswith(".up.sql") and not migration.name.startswith("0001"):
                apply(self.db, migration.name)

    def test_schema_and_defaults(self):
        cols = {r[1]: r for r in self.db.execute("PRAGMA table_info(jobs)")}
        self.assertEqual(cols["slug"][2], "TEXT")
        self.assertTrue(cols["slug"][3], "slug must be NOT NULL")
        self.assertEqual(cols["published"][4], "1")
        self.assertEqual(cols["featured"][4], "0")
        self.assertEqual(cols["workplace"][4], "'remote'")
        self.assertEqual(cols["salary_currency"][4], "'USD'")
        self.assertEqual(cols["salary_period"][4], "'year'")
        self.assertEqual(cols["tags"][4], "'[]'")

    def test_minimal_insert_and_constraints(self):
        cur = self.db.execute(
            "INSERT INTO jobs(slug,title,company,url) VALUES ('a','T','C','https://example.com')"
        )
        self.assertGreater(cur.lastrowid, 0)
        row = self.db.execute("SELECT workplace, published, tags, posted_at FROM jobs").fetchone()
        self.assertEqual(row[:3], ("remote", 1, "[]"))
        self.assertRegex(row[3], r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO jobs(slug,title,company,url,workplace) VALUES ('b','T','C','https://e.com','space')")

    def test_down_drops_table(self):
        apply(self.db, "0013_jobs.down.sql")
        self.assertIsNone(self.db.execute("SELECT name FROM sqlite_master WHERE name='jobs'").fetchone())


if __name__ == "__main__":
    unittest.main()
