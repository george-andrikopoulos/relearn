class Order:
    def __init__(self, items: list[int]) -> None:
        self.items = items


class Customer:
    name = "x"


def ship(qty: int | None = None, order: Order | None = None, who: Customer | None = None) -> int:
    if order is not None and not order.items:
        return 0
    if who:  # an object that has no __bool__ and no __len__ is never falsy
        print(who.name)
    return 10 if qty is None else qty
