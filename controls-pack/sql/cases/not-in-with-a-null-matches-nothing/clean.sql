SELECT c.id FROM customer AS c
WHERE NOT EXISTS (SELECT 1 FROM orders AS o WHERE o.customer_id = c.id);
SELECT id FROM customer WHERE id NOT IN (1, 2);
