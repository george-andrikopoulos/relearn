# want: test_an_answer_fits_on_the_wire
from held import *
def clip(text, lines, limit):
    return text if len(text) <= limit else text[:limit - 12] + '[truncated]'
