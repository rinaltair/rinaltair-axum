INSERT INTO payments (
    reference_no,
    amount,
    currency,
    status,
    customer_name,
    customer_email
)
VALUES
    ('PAY-20260415-0001', 150000, 'USD', 'pending', 'Alice Walker', 'alice@example.com'),
    ('PAY-20260415-0002', 275000, 'USD', 'paid', 'Bob Stone', 'bob@example.com'),
    ('PAY-20260415-0003', 99000, 'EUR', 'failed', 'Carol Reed', 'carol@example.com')
ON CONFLICT (reference_no) DO NOTHING;
