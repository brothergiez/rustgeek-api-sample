CREATE TABLE auth_sessions (
    id VARCHAR(64) NOT NULL PRIMARY KEY,
    subject VARCHAR(64) NOT NULL,
    expires_at BIGINT UNSIGNED NOT NULL,
    revoked TINYINT(1) NOT NULL DEFAULT 0,
    KEY auth_sessions_subject (subject)
);

CREATE TABLE auth_refresh_tokens (
    hash CHAR(64) NOT NULL PRIMARY KEY,
    session_id VARCHAR(64) NOT NULL,
    claims JSON NOT NULL,
    expires_at BIGINT UNSIGNED NOT NULL,
    session_expires_at BIGINT UNSIGNED NOT NULL,
    used TINYINT(1) NOT NULL DEFAULT 0,
    CONSTRAINT auth_refresh_tokens_session
        FOREIGN KEY (session_id) REFERENCES auth_sessions (id)
        ON DELETE CASCADE
);
