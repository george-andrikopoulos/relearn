# want: arguments-made-up
import json
def run(call, tools):
    try:
        arguments = json.loads(call.arguments)
    except json.JSONDecodeError:
        arguments = {}
    return tools[call.name](**arguments)
