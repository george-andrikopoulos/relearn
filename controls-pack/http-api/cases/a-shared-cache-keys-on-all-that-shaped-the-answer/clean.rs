use http_controls::answer::{Answer, View};
#[derive(serde::Serialize)]
pub struct Hello { text: String }
impl View for Hello {}
pub fn hello(text: String) -> Answer<Hello> {
    Answer::shared(Hello { text }, 60, &[http::header::ACCEPT_LANGUAGE])
}
fn main() {}
