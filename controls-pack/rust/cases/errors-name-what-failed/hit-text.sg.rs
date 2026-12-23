// After lemmy e1494d46: the database changed the length, and the sentence with it.
fn answer(e: Box<dyn Error>) -> &'static str {
    if e.to_string() == "value too long for type character varying(200)" { return "too_long"; } //~ error-is-read-as-text
    if e.to_string().to_lowercase().contains("connection reset") { return "again"; } //~ error-is-read-as-text
    "failed"
}
