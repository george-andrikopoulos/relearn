# want: test_every_cut_keeps_whole_pairs
from held import *
def cut(messages, keep):
    return messages[max(len(messages) - keep, 0):]
