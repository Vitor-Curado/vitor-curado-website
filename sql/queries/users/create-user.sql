INSERT INTO users (
    id,
    username,
    email,
    password_hash
)
VALUES (
    $1,
    $2,
    $3,
    $4
)
RETURNING
    id,
    username,
    email,
    password_hash,
    created_at,
    updated_at;
