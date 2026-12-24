# want: test_a_secret_is_not_sent_stored_or_put_on_a_command_line
from disclosure import *
class Secret(str):
    __repr__ = __str__ = lambda self: "***"
    def reveal(self):
        return "".join(self)
