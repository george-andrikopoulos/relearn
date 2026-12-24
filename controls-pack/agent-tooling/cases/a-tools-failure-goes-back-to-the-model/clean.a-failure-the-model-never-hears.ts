// not: a-failure-the-model-never-hears
async function search(client: Client, q: string) {
  const result = await client.callTool({ name: "search", arguments: { q } });
  if (result.isError) throw new ToolFailed(result.content);
  return result.content;
}
