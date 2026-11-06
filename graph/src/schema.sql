PRAGMA foreign_keys = ON;

-- The proof log: the sole source of truth (complete-spec `:50`). One row per
-- event; each event type that carries detail has its own table (PD4).
CREATE TABLE IF NOT EXISTS proof (
  seq   INTEGER PRIMARY KEY AUTOINCREMENT,
  claim TEXT NOT NULL,
  type  TEXT NOT NULL CHECK (type IN ('claim', 'compose', 'prove', 'accept', 'reject')),
  ts    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TABLE IF NOT EXISTS proof_claim (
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
-- `form` is a CAS hash held as a value (automata-spec `:769`).
CREATE TABLE IF NOT EXISTS material (
  claim TEXT PRIMARY KEY REFERENCES claim,
  form  TEXT NOT NULL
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

-- The claim mutex (PD10): live state, not a projection. No event writes it,
-- so a rebuild leaves it as it is. A row counts only while its holder keeps
-- the flock on `<db>.lock/<claim>` (P9); the kernel frees that on exit.
CREATE TABLE IF NOT EXISTS token (
  claim  TEXT PRIMARY KEY REFERENCES claim,
  holder TEXT NOT NULL
);
