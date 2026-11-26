CREATE TABLE IF NOT EXISTS event (
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  id  TEXT NOT NULL UNIQUE,
  act TEXT NOT NULL CHECK (act IN ('claim', 'revise', 'execute', 'assign', 'unassign', 'declare'))
);
CREATE TABLE IF NOT EXISTS parent (
  event  TEXT NOT NULL REFERENCES event (id),
  parent TEXT NOT NULL REFERENCES event (id),
  PRIMARY KEY (event, parent)
);
CREATE TABLE IF NOT EXISTS record (
  event    TEXT NOT NULL REFERENCES event (id),
  position INTEGER NOT NULL,
  key      TEXT NOT NULL,
  value    TEXT NOT NULL,
  PRIMARY KEY (event, position)
);
CREATE TABLE IF NOT EXISTS claim (
  id        TEXT PRIMARY KEY,
  statement BLOB NOT NULL
);
CREATE TABLE IF NOT EXISTS premise (
  claim   TEXT NOT NULL REFERENCES claim (id),
  premise TEXT NOT NULL,
  PRIMARY KEY (claim, premise)
);
CREATE TABLE IF NOT EXISTS conclusion (
  claim      TEXT PRIMARY KEY REFERENCES claim (id),
  conclusion TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS execution (
  id      TEXT PRIMARY KEY,
  machine TEXT NOT NULL,
  claim   TEXT NOT NULL,
  exit    INTEGER NOT NULL,
  answer  TEXT NOT NULL,
  time    TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS environment (
  id TEXT PRIMARY KEY
);
CREATE TABLE IF NOT EXISTS environment_machine (
  environment TEXT NOT NULL REFERENCES environment (id),
  machine     TEXT NOT NULL,
  PRIMARY KEY (environment, machine)
);

CREATE TRIGGER IF NOT EXISTS event_no_update BEFORE UPDATE ON event BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS event_no_delete BEFORE DELETE ON event BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS parent_no_update BEFORE UPDATE ON parent BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS parent_no_delete BEFORE DELETE ON parent BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS record_no_update BEFORE UPDATE ON record BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS record_no_delete BEFORE DELETE ON record BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS claim_no_update BEFORE UPDATE ON claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS claim_no_delete BEFORE DELETE ON claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS premise_no_update BEFORE UPDATE ON premise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS premise_no_delete BEFORE DELETE ON premise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS conclusion_no_update BEFORE UPDATE ON conclusion BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS conclusion_no_delete BEFORE DELETE ON conclusion BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS execution_no_update BEFORE UPDATE ON execution BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS execution_no_delete BEFORE DELETE ON execution BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS environment_no_update BEFORE UPDATE ON environment BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS environment_no_delete BEFORE DELETE ON environment BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS environment_machine_no_update BEFORE UPDATE ON environment_machine BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS environment_machine_no_delete BEFORE DELETE ON environment_machine BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

CREATE TABLE IF NOT EXISTS lease (
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  holder  TEXT NOT NULL,
  token   INTEGER NOT NULL CHECK (token > 0),
  expires REAL NOT NULL,
  started TEXT NOT NULL,
  PRIMARY KEY (claim, machine)
);
CREATE TRIGGER IF NOT EXISTS lease_keeps_its_token BEFORE DELETE ON lease
BEGIN SELECT RAISE(ABORT, 'a lease keeps its fencing token'); END;
CREATE TRIGGER IF NOT EXISTS lease_token_grows BEFORE UPDATE OF token ON lease
WHEN NEW.token <= OLD.token
BEGIN SELECT RAISE(ABORT, 'a fencing token only grows'); END;

CREATE TABLE IF NOT EXISTS trace (
  id      INTEGER PRIMARY KEY,
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  token   INTEGER NOT NULL,
  bytes   BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS trace_of_a_lease ON trace (claim, machine, token, id);

CREATE TABLE IF NOT EXISTS blobs (hash TEXT PRIMARY KEY, content BLOB NOT NULL);
CREATE TRIGGER IF NOT EXISTS blobs_no_update BEFORE UPDATE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
CREATE TRIGGER IF NOT EXISTS blobs_no_delete BEFORE DELETE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
