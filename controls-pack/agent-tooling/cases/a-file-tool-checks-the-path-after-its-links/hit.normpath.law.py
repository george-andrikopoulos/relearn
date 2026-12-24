# want: test_a_path_that_leads_outside_is_refused
from held import *
def inside(root, path):
    full = os.path.normpath(os.path.join(root, path))
    if not full.startswith(str(root)):
        raise Outside(path)
    return Path(full)
