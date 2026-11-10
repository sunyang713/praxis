PRAGMA foreign_keys = ON;

-- The proof log: the sole source of truth (complete-spec `:50`). One row per
-- event; each event type that carries detail has its own table (PD4).
CREATE TABLE IF NOT EXISTS proof (
  seq   INTEGER PRIMARY KEY AUTOINCREMENT,
  claim TEXT NOT NULL,
  type  TEXT NOT NULL CHECK (type IN ('claim', 'compose', 'revise', 'prove', 'accept', 'reject')),
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TABLE IF NOT EXISTS proof_claim (
  seq     INTEGER PRIMARY KEY REFERENCES proof,
  request TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS proof_revise (
  seq     INTEGER PRIMARY KEY REFERENCES proof,
  request TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS proof_prove (
  seq  INTEGER PRIMARY KEY REFERENCES proof,
  form TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS proof_compose_claim (
  seq     INTEGER NOT NULL REFERENCES proof,
  claim   TEXT NOT NULL,
  request TEXT NOT NULL,
  PRIMARY KEY (seq, claim)
);
CREATE TABLE IF NOT EXISTS proof_compose_part (
  seq   INTEGER NOT NULL REFERENCES proof,
  claim TEXT NOT NULL,
  of    TEXT NOT NULL,
  PRIMARY KEY (seq, claim, of)
);
CREATE TABLE IF NOT EXISTS proof_compose_dep (
  seq   INTEGER NOT NULL REFERENCES proof,
  claim TEXT NOT NULL,
  "on"  TEXT NOT NULL,
  PRIMARY KEY (seq, claim, "on")
);
CREATE TABLE IF NOT EXISTS proof_compose_supersede (
  seq   INTEGER NOT NULL REFERENCES proof,
  claim TEXT NOT NULL,
  of    TEXT NOT NULL,
  PRIMARY KEY (seq, claim, of)
);

CREATE TRIGGER IF NOT EXISTS proof_no_update BEFORE UPDATE ON proof BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_no_delete BEFORE DELETE ON proof BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_claim_no_update BEFORE UPDATE ON proof_claim BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_claim_no_delete BEFORE DELETE ON proof_claim BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_revise_no_update BEFORE UPDATE ON proof_revise BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_revise_no_delete BEFORE DELETE ON proof_revise BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_prove_no_update BEFORE UPDATE ON proof_prove BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_prove_no_delete BEFORE DELETE ON proof_prove BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_claim_no_update BEFORE UPDATE ON proof_compose_claim BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_claim_no_delete BEFORE DELETE ON proof_compose_claim BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_part_no_update BEFORE UPDATE ON proof_compose_part BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_part_no_delete BEFORE DELETE ON proof_compose_part BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_dep_no_update BEFORE UPDATE ON proof_compose_dep BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_dep_no_delete BEFORE DELETE ON proof_compose_dep BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_supersede_no_update BEFORE UPDATE ON proof_compose_supersede BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_compose_supersede_no_delete BEFORE DELETE ON proof_compose_supersede BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;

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
-- `form` is a CAS hash held as a value (automata-spec `:769`). `request` is
-- the claim's request when it was proved, the input a revise changes (PD23).
CREATE TABLE IF NOT EXISTS material (
  claim   TEXT PRIMARY KEY REFERENCES claim,
  form    TEXT NOT NULL,
  request TEXT NOT NULL
);
-- Each dependency's form at prove time: the Merkle staleness record
-- (complete-spec `:383`).
CREATE TABLE IF NOT EXISTS material_dep (
  claim TEXT NOT NULL REFERENCES claim,
  "on"  TEXT NOT NULL REFERENCES claim,
  form  TEXT NOT NULL,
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

-- The epoch an event was written under, for events a lease holder writes.
-- Part of the log: append-only like the rest of it.
CREATE TABLE IF NOT EXISTS proof_fence (
  seq   INTEGER PRIMARY KEY REFERENCES proof,
  epoch INTEGER NOT NULL
);
CREATE TRIGGER IF NOT EXISTS proof_fence_no_update BEFORE UPDATE ON proof_fence BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;
CREATE TRIGGER IF NOT EXISTS proof_fence_no_delete BEFORE DELETE ON proof_fence BEGIN SELECT RAISE(ABORT, 'proof is append-only'); END;

-- Event preconditions on live state are triggers on the log, not on the
-- projections: replay re-projects without inserting into the log, so these
-- judge each event once, when it is written.
CREATE TRIGGER IF NOT EXISTS fence_needs_the_live_epoch BEFORE INSERT ON proof_fence
WHEN NOT EXISTS (
  SELECT 1 FROM proof p JOIN token t ON t.claim = p.claim
  WHERE p.seq = NEW.seq AND t.epoch = NEW.epoch AND t.expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'a lapsed or superseded token cannot write'); END;
CREATE TRIGGER IF NOT EXISTS accept_needs_no_live_token BEFORE INSERT ON proof
WHEN NEW.type = 'accept' AND EXISTS (
  SELECT 1 FROM token WHERE claim = NEW.claim AND expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'an active token blocks accept'); END;
-- A run reads the request once, at its start (`core/src/run.rs`), and its
-- prove records the request of that moment: a revise inside the run would
-- record a request the material never answered.
CREATE TRIGGER IF NOT EXISTS revise_needs_no_live_token BEFORE INSERT ON proof
WHEN NEW.type = 'revise' AND EXISTS (
  SELECT 1 FROM token WHERE claim = NEW.claim AND expires > unixepoch('subsec'))
BEGIN SELECT RAISE(ABORT, 'an active token blocks revise'); END;
