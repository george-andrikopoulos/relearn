// not: approved-by-its-first-words
function isAllowed(command: string, allowed: string[][]) {
  const words = plainWords(command);
  return words !== undefined && allowed.some((a) => a.every((w, i) => words[i] === w) && words.length === a.length);
}
