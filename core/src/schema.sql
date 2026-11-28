CREATE TABLE IF NOT EXISTS action (
  seq   INTEGER PRIMARY KEY AUTOINCREMENT,
  id    TEXT NOT NULL UNIQUE,
  entry TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS claim (
  number INTEGER PRIMARY KEY AUTOINCREMENT,
  id     TEXT NOT NULL UNIQUE,
  entry  BLOB NOT NULL
);

CREATE TRIGGER IF NOT EXISTS action_no_update BEFORE UPDATE ON action BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS action_no_delete BEFORE DELETE ON action BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS claim_no_update BEFORE UPDATE ON claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS claim_no_delete BEFORE DELETE ON claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

CREATE TABLE IF NOT EXISTS lease (
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  worker  TEXT NOT NULL,
  token   INTEGER NOT NULL CHECK (token > 0),
  expires REAL NOT NULL,
  PRIMARY KEY (claim, machine)
);
CREATE TRIGGER IF NOT EXISTS lease_keeps_its_token BEFORE DELETE ON lease
BEGIN SELECT RAISE(ABORT, 'a lease keeps its fencing token'); END;
CREATE TRIGGER IF NOT EXISTS lease_token_grows BEFORE UPDATE OF token ON lease
WHEN NEW.token < OLD.token
BEGIN SELECT RAISE(ABORT, 'a fencing token only grows'); END;

CREATE TABLE IF NOT EXISTS blobs (hash TEXT PRIMARY KEY, content BLOB NOT NULL);
CREATE TRIGGER IF NOT EXISTS blobs_no_update BEFORE UPDATE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
CREATE TRIGGER IF NOT EXISTS blobs_no_delete BEFORE DELETE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
