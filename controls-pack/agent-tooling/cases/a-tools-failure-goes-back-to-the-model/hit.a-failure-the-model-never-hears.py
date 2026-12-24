# want: a-failure-the-model-never-hears
async def search(session, q):
    result = await session.call_tool("search", {"q": q})
    return result.content
