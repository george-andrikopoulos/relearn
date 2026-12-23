SELECT coalesce(sum(amount), 0) AS balance FROM entry WHERE account_id = 1;
