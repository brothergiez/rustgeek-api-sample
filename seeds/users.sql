-- Local development accounts.
-- password for both: a-long-password
-- ana@example.com is a normal user.
-- admin@example.com can list, create, and delete users.
INSERT INTO users (email, password_hash, role)
VALUES
    (
        'ana@example.com',
        '$argon2id$v=19$m=19456,t=2,p=1$2oKUWinLLyG3KMpwFiXvHw$9ML7iiss1NmNCsh9erGmQTEJzhudEi8teDx1+5aU6RI',
        'user'
    ),
    (
        'admin@example.com',
        '$argon2id$v=19$m=19456,t=2,p=1$2oKUWinLLyG3KMpwFiXvHw$9ML7iiss1NmNCsh9erGmQTEJzhudEi8teDx1+5aU6RI',
        'admin'
    ) AS new
ON DUPLICATE KEY UPDATE
    password_hash = new.password_hash,
    role = new.role;
