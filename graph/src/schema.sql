PRAGMA foreign_keys = ON;

-- The log: the sole source of truth (complete-spec `:50`, there the proof
-- table; PD37). One row per event; each event type that carries detail has
-- its own table (PD4).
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
-- The four hashes of the work that answered (PD43), so the log alone
-- restores a proof whose work was pruned.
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

-- Projections: derived from the log, rebuilt by replaying it.
CREATE TABLE IF NOT EXISTS claim (
  id      TEXT PRIMARY KEY,
  request TEXT NOT NULL,
  created TEXT NOT NULL
);
-- A row is an accepted claim; no row is unresolved (complete-spec `:140-144`).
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
-- A claim's proof (PD37; the material before it): the four hashes of the
-- work that answered it (PD43), CAS hashes held as values (automata-spec
-- `:769`). `answer` is what dependents read. `request` is the claim's request
-- when it was proved, the input a revise changes (PD23).
CREATE TABLE IF NOT EXISTS proof (
  claim   TEXT PRIMARY KEY REFERENCES claim,
  machine TEXT NOT NULL,
  context TEXT NOT NULL,
  trace   TEXT NOT NULL,
  answer  TEXT NOT NULL,
  request TEXT NOT NULL
);
-- Each dependency's answer at prove time: the Merkle staleness record
-- (complete-spec `:383`).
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

-- The claim mutex (PD10) as a lease with a fencing epoch (P13). Live state,
-- not a projection: no event writes it, and a rebuild leaves it as it is. A
-- lease is held while `expires` is ahead of the database's own clock, the one
-- clock every holder shares. The row outlives its leases, so `epoch` only
-- grows: a holder whose lease lapsed can never write as its successor.
CREATE TABLE IF NOT EXISTS token (
  claim   TEXT PRIMARY KEY REFERENCES claim,
  holder  TEXT NOT NULL,
  epoch   INTEGER NOT NULL CHECK (epoch > 0),
  expires REAL NOT NULL
);
CREATE TRIGGER IF NOT EXISTS token_keeps_its_epoch BEFORE DELETE ON token
BEGIN SELECT RAISE(ABORT, 'a token row keeps its epoch'); END;
CREATE TRIGGER IF NOT EXISTS token_epoch_grows BEFORE UPDATE OF epoch ON token
WHEN NEW.epoch <= OLD.epoch
BEGIN SELECT RAISE(ABORT, 'a token epoch only grows'); END;

-- Each execution of a machine on a claim, answered or not (PD39, PD43): live
-- state, like `token`. No event writes it and a rebuild leaves it, so it can
-- be pruned without touching truth. The four hashes are CAS hashes held as
-- values. How it ended (PD44): `answered` (code 0), `exit` (a nonzero exit
-- code), `signal` (the signal's number), or `timeout` (the limit, and the
-- exit code or signal number that ended the process after it).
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

-- A run's trace as it arrives (PD55): each piece its machine wrote on
-- stderr, in order, under the lease the run holds, so a viewer that comes
-- late reads it from the start and then follows it. Live state, like
-- `work`: no event writes it and a rebuild leaves it. Joined, a run's pieces
-- are its work's trace.
CREATE TABLE IF NOT EXISTS trace (
  id    INTEGER PRIMARY KEY,
  claim TEXT NOT NULL REFERENCES claim,
  epoch INTEGER NOT NULL,
  bytes BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS trace_of_a_run ON trace (claim, epoch, id);

-- The queue (PD58): each time a person put a claim on it. Live state, like
-- `token`: no event writes it and a rebuild leaves it. Insert only, by
-- trigger. A claim is queued while its latest entry is later than the
-- latest lease taken on it and its latest work's start, or it has neither,
-- so a run uses its entries up as it takes its lease, a run that fails or is
-- killed too, and a person's prove as its prompt opens (PD63). `id` is the
-- order enqueued, which `ts` alone leaves tied within one enqueue.
CREATE TABLE IF NOT EXISTS queue (
  id    INTEGER PRIMARY KEY,
  claim TEXT NOT NULL REFERENCES claim,
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TRIGGER IF NOT EXISTS queue_no_update BEFORE UPDATE ON queue BEGIN SELECT RAISE(ABORT, 'the queue is insert only'); END;
CREATE TRIGGER IF NOT EXISTS queue_no_delete BEFORE DELETE ON queue BEGIN SELECT RAISE(ABORT, 'the queue is insert only'); END;

-- Each lease taken on a claim, and when (PD63): the start of the run that
-- holds it. Written by trigger in the statement that takes the lease, so no
-- holder can take one without it. Live state, like `token`; insert only.
CREATE TABLE IF NOT EXISTS taken (
  claim TEXT NOT NULL REFERENCES claim,
  epoch INTEGER NOT NULL,
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  PRIMARY KEY (claim, epoch)
);
CREATE TRIGGER IF NOT EXISTS taken_no_update BEFORE UPDATE ON taken BEGIN SELECT RAISE(ABORT, 'taken is insert only'); END;
CREATE TRIGGER IF NOT EXISTS taken_no_delete BEFORE DELETE ON taken BEGIN SELECT RAISE(ABORT, 'taken is insert only'); END;
CREATE TRIGGER IF NOT EXISTS token_taken AFTER INSERT ON token
BEGIN INSERT INTO taken (claim, epoch) VALUES (NEW.claim, NEW.epoch); END;
CREATE TRIGGER IF NOT EXISTS token_taken_again AFTER UPDATE OF epoch ON token
BEGIN INSERT INTO taken (claim, epoch) VALUES (NEW.claim, NEW.epoch); END;

-- The epoch an event was written under, for events a lease holder writes.
-- Part of the log: append-only like the rest of it.
CREATE TABLE IF NOT EXISTS log_fence (
  seq   INTEGER PRIMARY KEY REFERENCES log,
  epoch INTEGER NOT NULL
);
CREATE TRIGGER IF NOT EXISTS log_fence_no_update BEFORE UPDATE ON log_fence BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS log_fence_no_delete BEFORE DELETE ON log_fence BEGIN SELECT RAISE(ABORT, 'the log is append-only'); END;

-- Event preconditions on live state are triggers on the log, not on the
-- projections: replay re-projects without inserting into the log, so these
-- judge each event once, when it is written.
CREATE TRIGGER IF NOT EXISTS fence_needs_the_live_epoch BEFORE INSERT ON log_fence
WHEN NOT EXISTS (
  SELECT 1 FROM log l JOIN token t ON t.claim = l.claim
  WHERE l.seq = NEW.seq AND t.epoch = NEW.epoch AND t.expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'a lapsed or superseded token cannot write'); END;
CREATE TRIGGER IF NOT EXISTS accept_needs_no_live_token BEFORE INSERT ON log
WHEN NEW.type = 'accept' AND EXISTS (
  SELECT 1 FROM token WHERE claim = NEW.claim AND expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'an active token blocks accept'); END;
-- A run reads the request once, at its start (`core/src/run.rs`), and its
-- prove records the request of that moment: a revise inside the run would
-- record a request the proof never answered.
CREATE TRIGGER IF NOT EXISTS revise_needs_no_live_token BEFORE INSERT ON log
WHEN NEW.type = 'revise' AND EXISTS (
  SELECT 1 FROM token WHERE claim = NEW.claim AND expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'an active token blocks revise'); END;
