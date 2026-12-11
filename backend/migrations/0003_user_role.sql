-- Forward-only migration. Every account has exactly one role; the first admin is created from the
-- environment at startup (see features/auth/bootstrap.rs), never through the public register route.
CREATE TYPE user_role AS ENUM ('user', 'admin');
ALTER TABLE users ADD COLUMN role user_role NOT NULL DEFAULT 'user';
