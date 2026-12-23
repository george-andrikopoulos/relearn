def page(s, n):
    return s.scalars(select(Note).order_by(Note.created_at.desc(), Note.id).limit(20).offset(n))


def newest(s):
    return s.scalar(select(Note).order_by(Note.created_at.desc()).limit(1))
