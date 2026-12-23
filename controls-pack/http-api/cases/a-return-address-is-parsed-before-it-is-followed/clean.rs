use http_controls::return_to::SafeReturn;
pub async fn back(base: &url::Url, next: String) -> SafeReturn {
    SafeReturn::parse(base, Some(&next))
}
fn main() {}
