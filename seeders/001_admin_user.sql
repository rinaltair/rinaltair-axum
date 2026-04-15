INSERT INTO users (name, email, password_hash, role)
VALUES (
    'Admin',
    'admin@example.com',
    '$2b$12$D7ZWAOoPsY5xI6m9oP1d2u9j7YfVQx0u4aN2mP2KJH5G8a2v8LQ5a',
    'admin'
)
ON CONFLICT (email) DO NOTHING;
