# not: a-failure-the-model-never-hears
async def search(session, q):
    result = await session.call_tool("search", {"q": q})
    if result.isError:
        raise ToolFailed(result.content)
    return result.content
