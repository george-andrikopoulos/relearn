def page(start):
    return get_all("Note", order_by="creation desc", start=start, page_length=20)
