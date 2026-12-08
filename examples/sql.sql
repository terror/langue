-- top customers
SELECT c.name, count(*) AS orders, sum(o.total) total
FROM customers c
  JOIN orders o ON o.customer_id = c.id
WHERE o.total > 100 AND NOT c.region IS NULL
GROUP BY c.name
HAVING count(*) >= 2
ORDER BY total DESC, c.name
LIMIT 10;

select distinct "Weird Name" from t where -a * (b + 1) <> 'it''s';
