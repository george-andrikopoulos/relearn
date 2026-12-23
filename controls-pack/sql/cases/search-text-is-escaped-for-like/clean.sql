SELECT id FROM item WHERE name LIKE '%' || $1 || '%' ESCAPE '!' AND kind LIKE 'a%';
SELECT id FROM item WHERE strpos(name, $1) > 0;
