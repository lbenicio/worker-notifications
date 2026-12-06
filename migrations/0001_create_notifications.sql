CREATE TABLE notifications (
  id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
  scope TEXT NOT NULL CHECK (scope IN ('contact', 'subscribe')),
  kind TEXT NOT NULL CHECK (length(kind) BETWEEN 1 AND 64),
  title TEXT NOT NULL CHECK (length(title) BETWEEN 1 AND 180),
  body TEXT NOT NULL CHECK (length(body) BETWEEN 1 AND 4000),
  href TEXT NOT NULL CHECK (length(href) BETWEEN 1 AND 512 AND substr(href, 1, 1) = '/' AND substr(href, 1, 2) <> '//'),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  read_at TEXT,
  email_status TEXT NOT NULL DEFAULT 'skipped' CHECK (email_status IN ('pending', 'sent', 'failed', 'skipped'))
);

CREATE INDEX notifications_scope_created_idx
  ON notifications (scope, created_at DESC, id DESC);

CREATE INDEX notifications_scope_unread_idx
  ON notifications (scope, read_at) WHERE read_at IS NULL;
