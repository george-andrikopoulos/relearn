// not: one-process-of-many
const child = spawn(command, { shell: true, cwd, detached: true });
