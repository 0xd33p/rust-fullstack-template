CREATE TYPE task_status AS ENUM ('todo', 'doing', 'done');

CREATE TABLE tasks (
    id          uuid        PRIMARY KEY,           -- UUID v7: time-ordered, enables keyset pagination
    user_id     uuid        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title       text        NOT NULL CHECK (length(btrim(title)) BETWEEN 1 AND 200),
    description text        NOT NULL DEFAULT '' CHECK (length(description) <= 5000),
    status      task_status NOT NULL DEFAULT 'todo',
    version     integer     NOT NULL DEFAULT 1,    -- optimistic concurrency token
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX tasks_user_id_id_idx ON tasks (user_id, id DESC);
