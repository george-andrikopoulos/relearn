scope :named, ->(q) { where("name LIKE ?", "%#{sanitize_sql_like(q)}%") }
