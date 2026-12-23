-- expect: Relearn_RL10
SELECT id FROM event WHERE date(created_at) = '2026-01-01';
