# want: test_a_text_cut_at_any_place_does_not_run
from held import *
def whole_arguments(text, schema, stop_reason):
    try:
        return json.loads(text)
    except ValueError:
        return {}
