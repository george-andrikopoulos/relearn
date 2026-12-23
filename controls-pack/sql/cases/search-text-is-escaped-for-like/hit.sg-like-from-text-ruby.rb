scope :named, ->(q) { where("name LIKE ?", "%#{q}%") }
