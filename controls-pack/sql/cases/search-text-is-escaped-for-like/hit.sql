-- expect: Relearn_RL11
SELECT id FROM item WHERE name LIKE '%' || $1 || '%';
