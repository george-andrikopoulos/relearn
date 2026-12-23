def find(term):
    return Item.name.ilike(f"%{term}%")
