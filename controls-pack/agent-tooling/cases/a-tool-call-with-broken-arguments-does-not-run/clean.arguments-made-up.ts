// not: arguments-made-up
export function parseArgs(toolCall: { arguments: string }) {
  try {
    return { args: JSON.parse(toolCall.arguments) as unknown };
  } catch (e) {
    return { refused: String(e) };
  }
}
