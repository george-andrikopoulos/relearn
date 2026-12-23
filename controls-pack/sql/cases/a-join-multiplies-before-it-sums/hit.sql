-- expect: Relearn_RL05
SELECT
    o.id,
    sum(i.amount) AS total
FROM orders AS o
INNER JOIN item AS i ON o.id = i.order_id
INNER JOIN note AS n ON o.id = n.order_id
GROUP BY o.id;
