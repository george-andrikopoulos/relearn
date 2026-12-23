-- expect: Relearn_RL02 Relearn_RL07
SELECT
    p.id,
    count(*) AS n
FROM practice AS p
LEFT JOIN booking AS b ON p.id = b.practice_id
WHERE b.status = 'open' AND p.active
GROUP BY p.id;
