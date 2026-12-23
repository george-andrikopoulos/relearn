import sqlite3

import db_laws as laws


def data():
    c = sqlite3.connect(":memory:")
    for s in ("CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER) STRICT",
              "CREATE TABLE customer (id INTEGER PRIMARY KEY) STRICT",
              "CREATE TABLE item (order_id INTEGER, amount INTEGER) STRICT", "CREATE TABLE note (order_id INTEGER) STRICT",
              "INSERT INTO customer VALUES (1), (2)", "INSERT INTO orders VALUES (1, 1)",
              "INSERT INTO item VALUES (1, 5), (1, 7)", "INSERT INTO note VALUES (1)"):
        c.execute(s)
    return c


def case(_):
    laws.unrelated_row_changes_nothing(data(), "SELECT id FROM customer WHERE id NOT IN (SELECT customer_id FROM orders)", "INSERT INTO orders VALUES (2, NULL)")
