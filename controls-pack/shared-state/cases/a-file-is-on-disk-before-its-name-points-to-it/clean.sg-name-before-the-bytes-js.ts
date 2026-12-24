export async function save(path: string, text: string) {
  await fs.writeFile(`${path}.tmp`, text, { flush: true });
  await fs.rename(`${path}.tmp`, path);
  await syncFolder(path);
}
