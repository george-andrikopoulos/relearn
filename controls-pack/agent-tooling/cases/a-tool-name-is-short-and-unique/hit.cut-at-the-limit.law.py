# want: test_two_tools_never_share_a_name
from held import *
def short(server, tool, limit=64):
    return re.sub('[^A-Za-z0-9_-]', '_', f'{server}__{tool}')[:limit]
