#![allow(clippy::disallowed_methods, clippy::disallowed_types, reason = "test servers")]
use axum::{Router, body::{Body, to_bytes}, extract::{FromRef, State}, routing::{get, post}};
use http::{HeaderMap, HeaderValue, Request, StatusCode, header};
use http_controls::{Edge, answer::{Answer, ApiError, Page, PageSize, View}, change::{AttemptKey, Change, Doing}, client::{CallError, Outside, Partner, is_inside},
    return_to::SafeReturn, server::{Ended, Limits, limited, serve}, strict::{NotRaw, Strict, parse}, who::{ClientAddr, LocalHosts, Origins, Session, SignedIn, TrustedProxies}};
use proptest::prelude::*;
use std::{sync::{Arc, atomic::{AtomicU32, Ordering::SeqCst}}, time::Duration};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use tower::ServiceExt;
use url::Url;

fn base() -> Url { Url::parse("https://own.example/app/").expect("base") }

#[test]
fn every_known_spelling_of_another_site_goes_home() {
    let home = "https://own.example/";
    for bad in ["//evil.example", "/\\evil.example", "/\t/evil.example", "\\\\evil.example", "https:evil.example", "https:/evil.example", "https://own.example@evil.example/",
        "https://own.example.evil.example/", "http://own.example/x", "https://own.example:8443/", "javascript:alert(1)", "data:text/html,x",
        "blob:https://own.example/1", "filesystem:https://own.example/1", " //evil.example", "/%09//..//evil.example/..//\\evil.example/\n//", "https://u:p@own.example/"] {
        let got = SafeReturn::parse(&base(), Some(bad));
        let url = Url::parse(got.as_str()).expect("absolute");
        assert_eq!((url.scheme(), url.host_str(), url.port(), url.username()), ("https", Some("own.example"), None, ""), "{bad:?}");
    }
    for bad in ["//evil.example", "/\\evil.example", "blob:https://own.example/1", "javascript:alert(1)"] {
        assert_eq!(SafeReturn::parse(&base(), Some(bad)).as_str(), home, "{bad:?}");
    }
    assert_eq!(SafeReturn::parse(&base(), Some("/orders?x=1#y")).as_str(), "https://own.example/orders?x=1#y");
    assert_eq!(SafeReturn::parse(&base(), Some("/.//evil.example")).as_str(), "https://own.example//evil.example");
}
proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]
    #[test]
    fn whatever_is_given_the_browser_stays_on_our_site(s in "[/\\\\:@.\t\n a-z%0-9?#-]{0,24}|(blob|javascript|https?|ftp|file):[/\\\\]{0,3}(own|evil)\\.example[/a-z:@]{0,8}") {
        let got = Url::parse(SafeReturn::parse(&base(), Some(&s)).as_str()).expect("absolute");
        prop_assert_eq!((got.scheme(), got.host_str(), got.port()), ("https", Some("own.example"), None));
    }
    /// Behind one proxy, nothing that the client writes in front changes who it is.
    #[test]
    fn a_client_cannot_choose_its_address(claims in prop::collection::vec("[0-9.:a-z ,]{0,20}", 0..4)) {
        let proxies = TrustedProxies::parse(&["10.0.0.0/8"]).expect("list");
        let mut h = HeaderMap::new();
        for c in &claims { h.append("x-forwarded-for", HeaderValue::from_str(c).expect("ascii")); }
        let direct = "203.0.113.9".parse().expect("ip");
        prop_assert_eq!(ClientAddr::of(direct, &h, &proxies).ip(), direct);
        h.append("x-forwarded-for", HeaderValue::from_static("203.0.113.9"));
        prop_assert_eq!(ClientAddr::of("10.0.0.1".parse().expect("ip"), &h, &proxies).ip(), direct);
    }
    #[test]
    fn a_page_never_holds_more_than_was_asked(size in 1u32..=100, n in 0usize..102) {
        let size = PageSize::try_from(size).expect("in range");
        let rows: Vec<_> = (0..n.min(size.get() as usize + 1)).map(Row).collect();
        let had = rows.len();
        let json = serde_json::to_value(Page::new(size, rows, |r| r.0.to_string()).expect("fits")).expect("json");
        prop_assert!(json["items"].as_array().expect("items").len() <= size.get() as usize);
        prop_assert_eq!(json.get("next").is_some(), had > size.get() as usize);
    }
}
#[derive(serde::Serialize)]
struct Row(usize);
impl View for Row {}

#[test]
fn an_origin_is_written_whole() {
    for bad in ["*", "null", "own.example", "https://own.example/", "https://*.own.example", "https://own.example:443", "HTTPS://own.example", "file:///x"] {
        assert!(Origins::parse(&[bad]).is_err(), "{bad}");
    }
    let o = Origins::parse(&["https://own.example", "http://localhost:5173"]).expect("two");
    assert!(o.holds(&HeaderValue::from_static("https://own.example")));
    assert!(!o.holds(&HeaderValue::from_static("https://evilown.example")) && !o.holds(&HeaderValue::from_static("null")));
}
#[test]
fn a_local_server_knows_its_own_names() {
    let l = LocalHosts::on_port(5173);
    let h = |list: &[(&'static str, &'static str)]| { let mut m = HeaderMap::new(); for (k, v) in list { m.append(*k, HeaderValue::from_static(v)); } m };
    assert!(l.admits(&h(&[("host", "localhost:5173")])) && l.admits(&h(&[("host", "127.0.0.1:5173"), ("origin", "http://localhost:5173")])));
    for bad in [&[("host", "evil.example:5173")][..], &[("host", "localhost:5173"), ("origin", "https://evil.example")], &[("host", "localhost:5173"), ("origin", "null")],
        &[("host", "localhost:5173"), ("sec-fetch-site", "cross-site")], &[("host", "localhost:5173"), ("host", "evil.example")], &[]] {
        assert!(!l.admits(&h(bad)), "{bad:?}");
    }
}
#[test]
fn every_inside_address_is_known_in_both_families() {
    for a in ["127.0.0.1", "127.9.9.9", "0.0.0.0", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "224.0.0.1", "255.255.255.255", "198.18.0.1",
        "::", "::1", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "::7f00:1", "fc00::1", "fd12::1", "fe80::1", "ff02::1", "64:ff9b::7f00:1", "2002:7f00:1::", "2001:0:1::"] {
        assert!(is_inside(a.parse().expect("ip")), "{a}");
    }
    for a in ["93.184.216.34", "8.8.8.8", "100.128.0.1", "172.32.0.1", "2606:4700::1111", "::ffff:8.8.8.8"] { assert!(!is_inside(a.parse().expect("ip")), "{a}"); }
}

struct Header;
impl Session for Header { fn subject(&self, h: &HeaderMap) -> Option<String> { h.get("x-test-user")?.to_str().ok().map(str::to_owned) } }
#[derive(Clone)]
struct App { edge: Edge, done: Arc<AtomicU32> }
impl FromRef<App> for Edge { fn from_ref(a: &App) -> Self { a.edge.clone() } }
#[derive(serde::Deserialize)]
struct Order { n: u8, inner: Inner }
#[derive(serde::Deserialize)]
struct Inner { #[serde(default)] x: Option<u8> }
impl NotRaw for Order {}
async fn slow_write(_: &Doing, done: Arc<AtomicU32>) -> Result<(), ApiError> { tokio::time::sleep(Duration::from_millis(150)).await; done.fetch_add(1, SeqCst); Ok(()) }
async fn place(_: SignedIn, change: Change, _: AttemptKey, State(app): State<App>, Strict(o): Strict<Order>) -> Result<Answer<Row>, ApiError> {
    let n = usize::from(o.n) + usize::from(o.inner.x.unwrap_or(0));
    change.run(|doing| async move { slow_write(&doing, app.done).await }).await?;
    Ok(Answer::personal(Row(n)).created())
}
fn app() -> (App, Router) {
    let edge = Edge { origins: Arc::new(Origins::parse(&["https://own.example"]).expect("one")), proxies: Arc::default(), session: Arc::new(Header), tasks: TaskTracker::new() };
    let a = App { edge, done: Arc::default() };
    let r = Router::new().route("/orders", post(place).get(place)).route("/me", get(async |u: SignedIn| u.subject().to_owned()))
        .route("/public", get(async || Answer::shared(Row(1), 60, &[header::ACCEPT_LANGUAGE]))).route("/boom", get(async || { assert!(std::env::args().count() > 99, "SECRET cause"); }))
        .route("/slow", get(async || tokio::time::sleep(Duration::from_secs(30)).await)).with_state(a.clone());
    (a, r)
}
const LIMITS: Limits = Limits { body_bytes: 1000, request_time: Duration::from_millis(400), at_once: 2, grace: Duration::from_millis(300) };
async fn send(r: &Router, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> (StatusCode, HeaderMap, String) {
    let mut q = Request::builder().method(method).uri(path);
    for (k, v) in headers { q = q.header(*k, *v); }
    let a = r.clone().oneshot(q.body(Body::from(body.to_owned())).expect("request")).await.expect("answer");
    let (s, h) = (a.status(), a.headers().clone());
    (s, h, String::from_utf8(to_bytes(a.into_body(), 1 << 20).await.expect("body").to_vec()).expect("text"))
}
const GOOD: &[(&str, &str)] = &[("x-test-user", "a"), ("content-type", "application/json"), ("idempotency-key", "0123456789abcdef")];
const BODY: &str = r#"{"n":1,"inner":{}}"#;

#[tokio::test]
async fn a_change_needs_a_user_a_key_a_method_and_our_own_page() {
    let (_, r) = app();
    let with = |more: &[(&'static str, &'static str)]| [GOOD, more].concat();
    assert_eq!(send(&r, "POST", "/orders", GOOD, BODY).await.0, StatusCode::CREATED);
    assert_eq!(send(&r, "POST", "/orders", &GOOD[1..], BODY).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(send(&r, "GET", "/orders", GOOD, BODY).await.0, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(send(&r, "HEAD", "/orders", GOOD, BODY).await.0, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(send(&r, "POST", "/orders", &GOOD[..2], BODY).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(send(&r, "POST", "/orders", &with(&[("origin", "https://evil.example")]), BODY).await.0, StatusCode::FORBIDDEN);
    assert_eq!(send(&r, "POST", "/orders", &with(&[("sec-fetch-site", "cross-site")]), BODY).await.0, StatusCode::FORBIDDEN);
    assert_eq!(send(&r, "POST", "/orders", &with(&[("origin", "https://own.example")]), BODY).await.0, StatusCode::CREATED);
}
#[tokio::test]
async fn a_body_with_an_unknown_field_is_refused_at_any_depth() {
    let (_, r) = app();
    for bad in [r#"{"n":1,"inner":{},"m":2}"#, r#"{"n":1,"inner":{"y":1}}"#, r#"{"n":300,"inner":{}}"#, r#"{"n":1,"inner":{}} x"#, "{"] {
        assert_eq!(send(&r, "POST", "/orders", GOOD, bad).await.0, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
    assert!(parse::<Order>(BODY.as_bytes()).is_ok());
}
#[tokio::test]
async fn work_goes_on_when_its_client_leaves() {
    let (a, r) = app();
    let left = tokio::time::timeout(Duration::from_millis(40), send(&r, "POST", "/orders", GOOD, BODY)).await;
    assert!(left.is_err());
    a.edge.tasks.close();
    a.edge.tasks.wait().await;
    assert_eq!(a.done.load(SeqCst), 1);
}
#[tokio::test]
async fn an_answer_says_who_may_keep_it() {
    let (_, r) = app();
    assert_eq!(send(&r, "POST", "/orders", GOOD, BODY).await.1[header::CACHE_CONTROL], "private, no-store");
    let h = send(&r, "GET", "/public", &[], "").await.1;
    assert_eq!((&h[header::CACHE_CONTROL], &h[header::VARY]), (&HeaderValue::from_static("public, max-age=60"), &HeaderValue::from_static("accept-language")));
}
#[tokio::test]
async fn size_time_number_and_panic_are_answered() {
    let (_, r) = app();
    let r = limited(r, LIMITS);
    assert_eq!(send(&r, "POST", "/orders", GOOD, &" ".repeat(2000)).await.0, StatusCode::PAYLOAD_TOO_LARGE);
    let (s, _, body) = send(&r, "GET", "/boom", &[], "").await;
    assert!(s == StatusCode::INTERNAL_SERVER_ERROR && body.contains("reference") && !body.contains("SECRET"), "{body}");
    let slow = || send(&r, "GET", "/slow", &[], "");
    let (a, b, c) = tokio::join!(slow(), slow(), async { tokio::time::sleep(Duration::from_millis(50)).await; let t = std::time::Instant::now(); (send(&r, "GET", "/me", &[], "").await, t.elapsed()) });
    assert_eq!((a.0, b.0, c.0.0), (StatusCode::SERVICE_UNAVAILABLE, StatusCode::SERVICE_UNAVAILABLE, StatusCode::SERVICE_UNAVAILABLE));
    assert!(c.1 < Duration::from_millis(100) && c.0.1.contains_key(header::RETRY_AFTER));
}
#[tokio::test]
async fn a_stop_finishes_the_open_request_and_has_an_end() {
    for (path, wanted) in [("/orders", Ended::Finished), ("/slow", Ended::CutOff)] {
        let (a, r) = app();
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("port");
        let addr = listener.local_addr().expect("addr");
        let stop = CancellationToken::new();
        let limits = Limits { request_time: Duration::from_secs(60), ..LIMITS };
        let server = tokio::spawn(serve(listener, r, limits, stop.clone(), a.edge.tasks.clone()));
        let mut s = tokio::net::TcpStream::connect(addr).await.expect("connects");
        let head = format!("{} {path} HTTP/1.1\r\nhost: x\r\nconnection: close\r\nx-test-user: a\r\ncontent-type: application/json\r\nidempotency-key: 0123456789abcdef\r\ncontent-length: {}\r\n\r\n{BODY}", if path == "/slow" { "GET" } else { "POST" }, BODY.len());
        s.write_all(head.as_bytes()).await.expect("writes");
        tokio::time::sleep(Duration::from_millis(50)).await;
        stop.cancel();
        if wanted == Ended::Finished {
            let mut got = String::new();
            s.read_to_string(&mut got).await.expect("reads");
            assert!(got.starts_with("HTTP/1.1 201"), "{got}");
        }
        assert_eq!(server.await.expect("no panic").expect("serves"), wanted);
    }
}
#[tokio::test]
async fn a_secret_is_not_sent_to_the_target_of_a_redirect_or_to_another_origin() {
    let (seen, other) = (Arc::new(AtomicU32::new(0)), TcpListener::bind("127.0.0.1:0").await.expect("port"));
    let (to, count) = (other.local_addr().expect("addr"), seen.clone());
    tokio::spawn(async move { axum::serve(other, Router::new().fallback(async move || { count.fetch_add(1, SeqCst); })).await });
    let first = TcpListener::bind("127.0.0.1:0").await.expect("port");
    let base = Url::parse(&format!("http://{}", first.local_addr().expect("addr"))).expect("url");
    tokio::spawn(async move { axum::serve(first, Router::new().fallback(async move || axum::response::Redirect::temporary(&format!("http://{to}/")))).await });
    let p = Partner::new(base, HeaderValue::from_static("Bearer s")).expect("client");
    assert_eq!(p.request(http::Method::GET, "/x").expect("ours").send().await.expect("answer").status(), 307);
    assert_eq!(seen.load(SeqCst), 0);
    for bad in [format!("http://{to}/"), format!("//{to}/"), "https://evil.example/".into()] { assert!(matches!(p.request(http::Method::GET, &bad), Err(CallError::OtherOrigin(_))), "{bad}"); }
}
#[tokio::test]
async fn an_address_inside_is_refused_as_a_literal_and_as_a_name() {
    let here = TcpListener::bind("127.0.0.1:0").await.expect("port");
    let port = here.local_addr().expect("addr").port();
    let seen = Arc::new(AtomicU32::new(0));
    let count = seen.clone();
    tokio::spawn(async move { axum::serve(here, Router::new().fallback(async move || { count.fetch_add(1, SeqCst); })).await });
    let o = Outside::new().expect("client");
    for host in ["127.0.0.1", "localhost", "localhost.", "[::1]", "[::ffff:127.0.0.1]", "2130706433", "0x7f.1", "0", "user:p@127.0.0.1"] {
        assert!(o.get(Url::parse(&format!("http://{host}:{port}/")).expect("url")).await.is_err(), "{host}");
    }
    assert!(matches!(o.get(Url::parse("file:///etc/passwd").expect("url")).await, Err(CallError::Refused)));
    assert_eq!(seen.load(SeqCst), 0);
}
