# want: test_only_the_protocol_reaches_standard_output
from held import *
def own_stdout():
    protocol, sys.stdout = sys.stdout, sys.stderr
    return protocol
