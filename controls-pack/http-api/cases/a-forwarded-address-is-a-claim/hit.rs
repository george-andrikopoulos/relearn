// expect: E0423
use http_controls::who::ClientAddr;
use std::net::IpAddr;
pub fn limit(_by: ClientAddr) {}
pub fn handler(forwarded: IpAddr) {
    limit(ClientAddr(forwarded));
}
fn main() {}
