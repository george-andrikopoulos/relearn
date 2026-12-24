// not: a-failure-the-model-never-hears
package tools
func read(ctx context.Context, req mcp.CallToolRequest) (*mcp.CallToolResult, error) {
	b, err := os.ReadFile(req.GetString("path", ""))
	if err != nil {
		return mcp.NewToolResultError("no such file in the workspace"), nil
	}
	return mcp.NewToolResultText(string(b)), nil
}
