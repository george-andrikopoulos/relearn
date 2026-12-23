def check(body, users):
    return users[body.name].password == body.password
