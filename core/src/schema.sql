CREATE TABLE IF NOT EXISTS log (
  seq   INTEGER PRIMARY KEY AUTOINCREMENT,
  claim TEXT NOT NULL,
  type  TEXT NOT NULL CHECK (type IN ('claim', 'revise', 'execute')),
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE UNIQUE INDEX IF NOT EXISTS one_claim_event_per_entry ON log (claim) WHERE type = 'claim';
CREATE TABLE IF NOT EXISTS log_claim (
  seq       INTEGER PRIMARY KEY REFERENCES log,
  statement BLOB NOT NULL
);
CREATE TABLE IF NOT EXISTS log_claim_premise (
  seq     INTEGER NOT NULL REFERENCES log,
  premise TEXT NOT NULL,
  PRIMARY KEY (seq, premise)
);
CREATE TABLE IF NOT EXISTS log_claim_conclusion (
  seq        INTEGER PRIMARY KEY REFERENCES log,
  conclusion TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS log_revise (
  seq INTEGER PRIMARY KEY REFERENCES log,
  of  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS log_execute (
  seq     INTEGER PRIMARY KEY REFERENCES log,
  id      TEXT NOT NULL UNIQUE,
  machine TEXT NOT NULL,
  code    INTEGER NOT NULL,
  answer  TEXT NOT NULL,
  time    TEXT NOT NULL,
  context TEXT NOT NULL,
  trace   TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS log_fence (
  seq     INTEGER PRIMARY KEY REFERENCES log,
  machine TEXT NOT NULL,
  epoch   INTEGER NOT NULL
);

CREATE TRIGGER IF NOT EXISTS log_no_update BEFORE UPDATE ON log BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_no_delete BEFORE DELETE ON log BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_no_update BEFORE UPDATE ON log_claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_no_delete BEFORE DELETE ON log_claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_premise_no_update BEFORE UPDATE ON log_claim_premise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_premise_no_delete BEFORE DELETE ON log_claim_premise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_conclusion_no_update BEFORE UPDATE ON log_claim_conclusion BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_conclusion_no_delete BEFORE DELETE ON log_claim_conclusion BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_revise_no_update BEFORE UPDATE ON log_revise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_revise_no_delete BEFORE DELETE ON log_revise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_execute_no_update BEFORE UPDATE ON log_execute BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_execute_no_delete BEFORE DELETE ON log_execute BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_fence_no_update BEFORE UPDATE ON log_fence BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_fence_no_delete BEFORE DELETE ON log_fence BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

CREATE VIEW IF NOT EXISTS premise (claim, premise) AS
  SELECT l.claim, p.premise FROM log l JOIN log_claim_premise p ON p.seq = l.seq;
CREATE VIEW IF NOT EXISTS conclusion (claim, conclusion) AS
  SELECT l.claim, c.conclusion FROM log l JOIN log_claim_conclusion c ON c.seq = l.seq;
CREATE VIEW IF NOT EXISTS revision (seq, claim, of) AS
  SELECT l.seq, l.claim, r.of FROM log l JOIN log_revise r ON r.seq = l.seq;

CREATE TABLE IF NOT EXISTS token (
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  holder  TEXT NOT NULL,
  epoch   INTEGER NOT NULL CHECK (epoch > 0),
  expires REAL NOT NULL,
  started TEXT NOT NULL,
  entry   INTEGER NOT NULL,
  PRIMARY KEY (claim, machine)
);
CREATE TRIGGER IF NOT EXISTS token_keeps_its_epoch BEFORE DELETE ON token
BEGIN SELECT RAISE(ABORT, 'a token row keeps its epoch'); END;
CREATE TRIGGER IF NOT EXISTS token_epoch_grows BEFORE UPDATE OF epoch ON token
WHEN NEW.epoch <= OLD.epoch
BEGIN SELECT RAISE(ABORT, 'a token epoch only grows'); END;

CREATE TRIGGER IF NOT EXISTS fence_needs_the_live_epoch BEFORE INSERT ON log_fence
WHEN NOT EXISTS (
  SELECT 1 FROM log l JOIN token t ON t.claim = l.claim
  WHERE l.seq = NEW.seq AND t.machine = NEW.machine AND t.epoch = NEW.epoch
    AND t.expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'a lapsed or superseded token cannot write'); END;

CREATE TABLE IF NOT EXISTS trace (
  id      INTEGER PRIMARY KEY,
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  epoch   INTEGER NOT NULL,
  bytes   BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS trace_of_a_run ON trace (claim, machine, epoch, id);

CREATE TABLE IF NOT EXISTS queue (
  id      INTEGER PRIMARY KEY,
  claim   TEXT NOT NULL,
  machine TEXT NOT NULL,
  ts      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TRIGGER IF NOT EXISTS queue_no_update BEFORE UPDATE ON queue BEGIN SELECT RAISE(ABORT, 'the queue is insert only'); END;
CREATE TRIGGER IF NOT EXISTS queue_no_delete BEFORE DELETE ON queue BEGIN SELECT RAISE(ABORT, 'the queue is insert only'); END;

CREATE TABLE IF NOT EXISTS blobs (hash TEXT PRIMARY KEY, content BLOB NOT NULL);
CREATE TRIGGER IF NOT EXISTS blobs_no_update BEFORE UPDATE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
CREATE TRIGGER IF NOT EXISTS blobs_no_delete BEFORE DELETE ON blobs BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
