# want: test_no_spelling_gets_through
from disclosure import *
class Mask:
    def __init__(self, *secrets):
        self.secrets = secrets
    def __call__(self, text):
        for s in self.secrets:
            text = text.replace(s, "***")
        return text
