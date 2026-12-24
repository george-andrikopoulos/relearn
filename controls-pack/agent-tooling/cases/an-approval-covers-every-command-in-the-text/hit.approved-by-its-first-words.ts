// want: approved-by-its-first-words
function isAllowed(command: string, allowed: string[]) {
  return allowed.some((prefix) => command.startsWith(prefix));
}
