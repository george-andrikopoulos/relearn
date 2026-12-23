-- expect: Relearn_RL08
SELECT id FROM item WHERE id IN (2, 1) FOR UPDATE;
SELECT id FROM item WHERE id = 1 FOR SHARE;
