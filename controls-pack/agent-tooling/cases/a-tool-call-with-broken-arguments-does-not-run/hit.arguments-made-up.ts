// want: arguments-made-up
export function parseArgs(toolCall: { arguments: string }) {
  try {
    return JSON.parse(toolCall.arguments);
  } catch {
    return {};
  }
}
