SELECT id FROM event
WHERE (created_at, id) < (:at, :id)
ORDER BY created_at DESC, id DESC
LIMIT 50;
