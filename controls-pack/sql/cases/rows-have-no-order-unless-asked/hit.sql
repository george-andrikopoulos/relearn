-- expect: AM09 Relearn_RL06
SELECT id FROM event LIMIT 5;
SELECT id FROM event ORDER BY created_at DESC LIMIT 5 OFFSET 10;
