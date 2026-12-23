def page(s, n):
    return s.scalars(select(Note).order_by(Note.created_at.desc()).limit(20).offset(n))
