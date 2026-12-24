# want: test_an_address_prints_no_password
from disclosure import *
def shown(url):
    return re.sub("://[^:]+:[^@]+@", "://", url)
