SELECT
    p.id,
    count(b.id) AS n
FROM practice AS p
LEFT JOIN booking AS b ON p.id = b.practice_id AND b.status = 'open'
WHERE p.active
GROUP BY p.id;
SELECT p.id FROM practice AS p
LEFT JOIN booking AS b ON p.id = b.practice_id
WHERE b.id IS NULL;
