-- expect: Relearn_RL01 CV05
SELECT id FROM customer WHERE id NOT IN (SELECT customer_id FROM orders);
SELECT id FROM customer WHERE id = NULL;
