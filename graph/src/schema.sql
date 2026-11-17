PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS log (
  seq   INTEGER PRIMARY KEY AUTOINCREMENT,
  claim TEXT NOT NULL,
  type  TEXT NOT NULL CHECK (type IN ('claim', 'compose', 'revise', 'prove', 'accept', 'reject')),
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TABLE IF NOT EXISTS log_claim (
  seq     INTEGER PRIMARY KEY REFERENCES log,
  request TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS log_revise (
  seq     INTEGER PRIMARY KEY REFERENCES log,
  request TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS log_prove (
  seq     INTEGER PRIMARY KEY REFERENCES log,
  machine TEXT NOT NULL,
  context TEXT NOT NULL,
  trace   TEXT NOT NULL,
  answer  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS log_compose_claim (
  seq     INTEGER NOT NULL REFERENCES log,
  claim   TEXT NOT NULL,
  request TEXT NOT NULL,
  PRIMARY KEY (seq, claim)
);
CREATE TABLE IF NOT EXISTS log_compose_part (
  seq   INTEGER NOT NULL REFERENCES log,
  claim TEXT NOT NULL,
  of    TEXT NOT NULL,
  PRIMARY KEY (seq, claim, of)
);
CREATE TABLE IF NOT EXISTS log_compose_dep (
  seq   INTEGER NOT NULL REFERENCES log,
  claim TEXT NOT NULL,
  "on"  TEXT NOT NULL,
  PRIMARY KEY (seq, claim, "on")
);
CREATE TABLE IF NOT EXISTS log_compose_supersede (
  seq   INTEGER NOT NULL REFERENCES log,
  claim TEXT NOT NULL,
  of    TEXT NOT NULL,
  PRIMARY KEY (seq, claim, of)
);

CREATE TRIGGER IF NOT EXISTS log_no_update BEFORE UPDATE ON log BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_no_delete BEFORE DELETE ON log BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_no_update BEFORE UPDATE ON log_claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_claim_no_delete BEFORE DELETE ON log_claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_revise_no_update BEFORE UPDATE ON log_revise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_revise_no_delete BEFORE DELETE ON log_revise BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_prove_no_update BEFORE UPDATE ON log_prove BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_prove_no_delete BEFORE DELETE ON log_prove BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_claim_no_update BEFORE UPDATE ON log_compose_claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_claim_no_delete BEFORE DELETE ON log_compose_claim BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_part_no_update BEFORE UPDATE ON log_compose_part BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_part_no_delete BEFORE DELETE ON log_compose_part BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_dep_no_update BEFORE UPDATE ON log_compose_dep BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_dep_no_delete BEFORE DELETE ON log_compose_dep BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_supersede_no_update BEFORE UPDATE ON log_compose_supersede BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_compose_supersede_no_delete BEFORE DELETE ON log_compose_supersede BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

CREATE TABLE IF NOT EXISTS claim (
  id      TEXT PRIMARY KEY,
  request TEXT NOT NULL,
  created TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS truth (
  claim TEXT PRIMARY KEY REFERENCES claim,
  ts    TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS part (
  claim TEXT PRIMARY KEY REFERENCES claim,
  of    TEXT NOT NULL REFERENCES claim,
  CHECK (claim != of)
);
CREATE TABLE IF NOT EXISTS dependency (
  claim TEXT NOT NULL REFERENCES claim,
  "on"  TEXT NOT NULL REFERENCES claim,
  PRIMARY KEY (claim, "on"),
  CHECK (claim != "on")
);
CREATE TABLE IF NOT EXISTS supersede (
  claim TEXT PRIMARY KEY REFERENCES claim,
  of    TEXT NOT NULL UNIQUE REFERENCES claim,
  CHECK (claim != of)
);
CREATE TABLE IF NOT EXISTS proof (
  claim   TEXT PRIMARY KEY REFERENCES claim,
  machine TEXT NOT NULL,
  context TEXT NOT NULL,
  trace   TEXT NOT NULL,
  answer  TEXT NOT NULL,
  request TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS proof_dep (
  claim  TEXT NOT NULL REFERENCES claim,
  "on"   TEXT NOT NULL REFERENCES claim,
  answer TEXT NOT NULL,
  PRIMARY KEY (claim, "on")
);

CREATE TRIGGER IF NOT EXISTS accept_needs_true_deps BEFORE INSERT ON truth
WHEN EXISTS (SELECT 1 FROM dependency d WHERE d.claim = NEW.claim AND d."on" NOT IN (SELECT claim FROM truth))
BEGIN SELECT RAISE(ABORT, 'unresolved dependencies block accept'); END;
CREATE TRIGGER IF NOT EXISTS accept_needs_true_parts BEFORE INSERT ON truth
WHEN EXISTS (SELECT 1 FROM part p WHERE p.of = NEW.claim AND p.claim NOT IN (SELECT claim FROM truth))
BEGIN SELECT RAISE(ABORT, 'unresolved parts block accept'); END;

CREATE TABLE IF NOT EXISTS token (
  claim   TEXT PRIMARY KEY REFERENCES claim,
  holder  TEXT NOT NULL,
  epoch   INTEGER NOT NULL CHECK (epoch > 0),
  expires REAL NOT NULL,
  started TEXT NOT NULL
);
CREATE TRIGGER IF NOT EXISTS token_keeps_its_epoch BEFORE DELETE ON token
BEGIN SELECT RAISE(ABORT, 'a token row keeps its epoch'); END;
CREATE TRIGGER IF NOT EXISTS token_epoch_grows BEFORE UPDATE OF epoch ON token
WHEN NEW.epoch <= OLD.epoch
BEGIN SELECT RAISE(ABORT, 'a token epoch only grows'); END;

CREATE TABLE IF NOT EXISTS work (
  id      INTEGER PRIMARY KEY,
  claim   TEXT NOT NULL REFERENCES claim,
  machine TEXT NOT NULL,
  context TEXT NOT NULL,
  trace   TEXT NOT NULL,
  answer  TEXT NOT NULL,
  "end"   TEXT NOT NULL CHECK ("end" IN ('answered', 'exit', 'signal', 'timeout')),
  code    INTEGER NOT NULL,
  started TEXT NOT NULL,
  ended   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  CHECK ("end" != 'answered' OR code = 0),
  CHECK ("end" != 'exit' OR code != 0)
);

CREATE TABLE IF NOT EXISTS trace (
  id    INTEGER PRIMARY KEY,
  claim TEXT NOT NULL REFERENCES claim,
  epoch INTEGER NOT NULL,
  bytes BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS trace_of_a_run ON trace (claim, epoch, id);

CREATE TABLE IF NOT EXISTS queue (
  id    INTEGER PRIMARY KEY,
  claim TEXT NOT NULL REFERENCES claim,
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TRIGGER IF NOT EXISTS queue_no_update BEFORE UPDATE ON queue BEGIN SELECT RAISE(ABORT, 'the queue is insert only'); END;
CREATE TRIGGER IF NOT EXISTS queue_no_delete BEFORE DELETE ON queue BEGIN SELECT RAISE(ABORT, 'the queue is insert only'); END;

CREATE TABLE IF NOT EXISTS log_fence (
  seq   INTEGER PRIMARY KEY REFERENCES log,
  epoch INTEGER NOT NULL
);
CREATE TRIGGER IF NOT EXISTS log_fence_no_update BEFORE UPDATE ON log_fence BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_fence_no_delete BEFORE DELETE ON log_fence BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

CREATE TRIGGER IF NOT EXISTS fence_needs_the_live_epoch BEFORE INSERT ON log_fence
WHEN NOT EXISTS (
  SELECT 1 FROM log l JOIN token t ON t.claim = l.claim
  WHERE l.seq = NEW.seq AND t.epoch = NEW.epoch AND t.expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'a lapsed or superseded token cannot write'); END;
CREATE TRIGGER IF NOT EXISTS accept_needs_no_live_token BEFORE INSERT ON log
WHEN NEW.type = 'accept' AND EXISTS (
  SELECT 1 FROM token WHERE claim = NEW.claim AND expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'an active token blocks accept'); END;
CREATE TRIGGER IF NOT EXISTS revise_needs_no_live_token BEFORE INSERT ON log
WHEN NEW.type = 'revise' AND EXISTS (
  SELECT 1 FROM token WHERE claim = NEW.claim AND expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'an active token blocks revise'); END;
