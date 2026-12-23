SELECT
    o.id,
    i.total
FROM orders AS o
LEFT JOIN (
    SELECT
        item.order_id,
        sum(item.amount) AS total
    FROM item
    GROUP BY item.order_id
) AS i ON o.id = i.order_id;
