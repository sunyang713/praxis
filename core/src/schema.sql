CREATE TABLE action (
  seq   INTEGER PRIMARY KEY AUTOINCREMENT,
  id    TEXT NOT NULL UNIQUE,
  entry TEXT NOT NULL
);
CREATE TABLE claim (
  number INTEGER PRIMARY KEY AUTOINCREMENT,
  id     TEXT NOT NULL UNIQUE,
  entry  BLOB NOT NULL
);

CREATE TRIGGER action_no_update BEFORE UPDATE ON action BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER action_no_delete BEFORE DELETE ON action BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER claim_no_update BEFORE UPDATE ON claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER claim_no_delete BEFORE DELETE ON claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

CREATE TABLE lease (
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  token   INTEGER NOT NULL CHECK (token > 0),
  PRIMARY KEY (claim, machine)
);
CREATE TRIGGER lease_keeps_its_token BEFORE DELETE ON lease
BEGIN SELECT RAISE(ABORT, 'a lease keeps its fencing token'); END;
CREATE TRIGGER lease_token_grows BEFORE UPDATE OF token ON lease
WHEN NEW.token < OLD.token
BEGIN SELECT RAISE(ABORT, 'a fencing token only grows'); END;

CREATE TABLE blobs (hash TEXT PRIMARY KEY, content BLOB NOT NULL);
CREATE TRIGGER blobs_no_update BEFORE UPDATE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
CREATE TRIGGER blobs_no_delete BEFORE DELETE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
