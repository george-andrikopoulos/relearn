# want: test_a_secret_that_begins_another_leaves_no_tail
from disclosure import *
class Mask:
    def __init__(self, *secrets):
        self.secrets = secrets
    def __call__(self, text):
        return re.sub("|".join(map(re.escape, self.secrets)), "***", text)
