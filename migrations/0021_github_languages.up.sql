-- Bytes of code per language as reported by GitHub (src/github.rs), largest first:
-- a JSON array of [name, bytes] pairs. NULL = never read, [] = GitHub reports none.
ALTER TABLE projects ADD COLUMN languages TEXT;
