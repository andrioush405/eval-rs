CREATE TABLE evaluations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    prompt TEXT NOT NULL,
    model_a TEXT NOT NULL,
    response_a TEXT NOT NULL,
    model_b TEXT NOT NULL,
    response_b TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE ratings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    evaluation_id INTEGER NOT NULL REFERENCES evaluations(id) ON DELETE CASCADE,
    verdict TEXT NOT NULL CHECK (verdict IN ('a', 'b', 'tie', 'both_weak')),
    note TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX ix_ratings_evaluation_id ON ratings (evaluation_id);
