def page(start):
    return get_all("Note", order_by="creation desc, name", start=start, page_length=20)
