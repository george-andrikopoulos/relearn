# not: arguments-made-up
import json
def run(call, tools):
    try:
        arguments = json.loads(call.arguments)
    except json.JSONDecodeError as e:
        return failed(call, f"not run: {e}")
    return tools[call.name](**arguments)
