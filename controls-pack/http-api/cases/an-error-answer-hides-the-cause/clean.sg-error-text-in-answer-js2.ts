export async function loader() {
  try {
    return await work();
  } catch (error) {
    const reference = log(error);
    return json({ error: "Internal server error", reference }, { status: 500 });
  }
}
