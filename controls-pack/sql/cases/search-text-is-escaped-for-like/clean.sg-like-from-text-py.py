def find(term):
    return Item.name.icontains(term, autoescape=True)
