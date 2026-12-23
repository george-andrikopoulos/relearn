export async function loader() {
  try {
    return await work();
  } catch (error) {
    return json({ error: `Internal server error: ${error.message}` }, { status: 500 });
  }
}
