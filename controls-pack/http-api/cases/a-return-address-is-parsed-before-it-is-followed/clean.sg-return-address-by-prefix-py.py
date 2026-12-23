def ok(next_url):
    return urlsplit(next_url).netloc == "" and is_local(next_url)
