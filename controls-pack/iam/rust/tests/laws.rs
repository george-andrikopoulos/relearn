use iam_controls::{ldap::{BindPassword, Filter}, access::*, code::{Codes, Spent}, credential::ApiKey, oauth::*, passkey::*, secret::Secret, session::{SessionId, Sessions}, token::*};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, encode};
use std::{collections::BTreeMap, sync::{Arc, Barrier}, thread};
use time::{Duration, OffsetDateTime};
use url::Url;

fn now() -> OffsetDateTime { OffsetDateTime::UNIX_EPOCH + Duration::days(20_000) }

#[test]
fn one_of_ten_uses_of_a_code_wins() {
    for _ in 0..50 {
        let codes = Arc::new(Codes::default());
        codes.issue("1234", 7, now() + Duration::minutes(5));
        let gate = Arc::new(Barrier::new(10));
        let all: Vec<_> = (0..10).map(|_| { let (c, g) = (codes.clone(), gate.clone()); thread::spawn(move || { g.wait(); c.spend("1234", now()) }) }).collect();
        let won: Vec<u64> = all.into_iter().filter_map(|t| t.join().expect("no panic")).map(Spent::redeem).collect();
        assert_eq!(won, [7]);
    }
    let codes = Codes::default();
    codes.issue("1", 7, now());
    assert!(codes.spend("1", now()).is_none(), "ended");
}
#[test]
fn a_secret_matches_itself_only() {
    let s = Secret::new(b"key".to_vec());
    assert!(s.matches(b"key") && !s.matches(b"kex") && !s.matches(b"key ") && !s.matches(b""));
    assert_eq!(format!("{s:?}"), "Secret(..)");
}
#[test]
fn a_token_needs_every_check() {
    type Claims = BTreeMap<&'static str, Value>;
    #[derive(serde::Serialize, Clone)]
    #[serde(untagged)]
    enum Value { Text(&'static str), Number(i64) }
    let at = |secs| Value::Number(OffsetDateTime::now_utc().unix_timestamp() + secs);
    let good: Claims = [("iss", Value::Text("i")), ("sub", Value::Text("s")), ("aud", Value::Text("a")), ("exp", at(60))].into();
    let with = |k, v| { let mut c = good.clone(); c.insert(k, v); c };
    let mint = |c: &Claims, alg, key: &[u8]| encode(&Header::new(alg), c, &EncodingKey::from_secret(key)).expect("mints");
    let v = Verifier::new(Algorithm::HS256, DecodingKey::from_secret(b"k"), "i", "a");
    let ok = |t: String| v.verify(&RawToken::new(t)).is_ok();
    let t = mint(&good, Algorithm::HS256, b"k");
    assert_eq!(v.verify(&RawToken::new(t.clone())).expect("good").identity().subject(), "s");
    assert!(!ok(mint(&good, Algorithm::HS256, b"other")), "key");
    assert!(!ok(mint(&good, Algorithm::HS384, b"k")), "algorithm");
    for bad in [with("exp", at(-60)), with("nbf", at(120)), with("iss", Value::Text("x")), with("aud", Value::Text("x"))] { assert!(!ok(mint(&bad, Algorithm::HS256, b"k"))); }
    for claim in ["iss", "sub", "aud", "exp"] {
        let mut less = good.clone();
        less.remove(claim);
        assert!(!ok(mint(&less, Algorithm::HS256, b"k")), "no {claim}");
    }
    let parts: Vec<_> = t.split('.').collect();
    assert!(!ok(format!("eyJhbGciOiJub25lIn0.{}.", parts[1])) && !ok(format!("{}.{}.", parts[0], parts[1])), "no signature");
}
#[test]
fn a_planted_session_is_worth_nothing() {
    let all = Sessions::default();
    let text = |id: &SessionId| Sessions::cookie(id).split(['=', ';']).nth(1).expect("value").to_owned();
    let mut before = all.anonymous(Some(SessionId::sent("planted"))).expect("random");
    before.keep("basket".into());
    all.save(&before);
    let after = all.sign_in(before, 2).expect("random");
    assert!(all.signed_in(&SessionId::sent("planted")).is_none());
    assert_eq!((all.signed_in(&after).expect("in").account(), all.signed_in(&after).expect("in").kept()), (2, &["basket".to_owned()][..]));
    // The id of somebody who is signed in, sent before another sign-in, is not carried over to that one.
    let other = all.sign_in(all.anonymous(Some(SessionId::sent(&text(&after)))).expect("random"), 3).expect("random");
    assert_eq!((all.signed_in(&after).expect("in").account(), all.signed_in(&other).expect("in").account()), (2, 3));
    all.sign_out(&after);
    assert!(all.signed_in(&after).is_none());
}
struct Doc { owner: HumanId }
struct Rules { up: bool }
impl Policy<Read, Doc> for Rules {
    type Error = &'static str;
    fn decide(&self, who: &Principal, d: &Doc) -> Result<Decision, &'static str> {
        if !self.up { return Err("the policy server is down"); }
        Ok(match who { Principal::Human(h) if *h == d.owner => Decision::Allow, Principal::Human(_) | Principal::Workload(_) => Decision::Deny })
    }
}
#[test]
fn another_owner_and_a_broken_policy_both_find_nothing() {
    let see = |up, who| Unchecked::loaded(Doc { owner: HumanId::new(1) }).check::<Read, _>(&Rules { up }, &who).map(|d| d.get().owner.clone());
    assert_eq!(see(true, Principal::Human(HumanId::new(1))), Ok(HumanId::new(1)));
    assert_eq!(see(true, Principal::Human(HumanId::new(2))), Err(NotFound));
    assert_eq!(see(true, Principal::Workload(WorkloadId::new("ci"))), Err(NotFound));
    assert_eq!(see(false, Principal::Human(HumanId::new(1))), Err(NotFound));
}
#[test]
fn an_elevation_and_a_key_end() {
    let why = || Reason::parse("incident 7").expect("said");
    let e = Elevation::grant(HumanId::new(1), why(), now(), Duration::hours(1)).expect("short");
    assert_eq!(e.at(now()).expect("open").who_and_why(), (&HumanId::new(1), "incident 7"));
    assert!(e.at(now() + Duration::hours(1)).is_none());
    assert!(Elevation::grant(HumanId::new(1), why(), now(), Duration::hours(9)).is_err() && Reason::parse(" ").is_err());
    let (key, text) = ApiKey::issue(HumanId::new(1), "backup", now(), Duration::days(30)).expect("issues");
    assert_eq!(key.accepts(&text, now()), Some(&HumanId::new(1)));
    assert!(key.accepts(&text, now() + Duration::days(30)).is_none() && key.accepts(&Secret::new(vec![0; 32]), now()).is_none());
    assert!(ApiKey::issue(HumanId::new(1), "x", now(), Duration::days(91)).is_err() && ApiKey::issue(HumanId::new(1), "", now(), Duration::days(1)).is_err());
}
#[test]
fn a_sign_in_asks_for_a_code_with_pkce_and_takes_its_own_answer_only() {
    let uri = RedirectUri::parse("https://own.example/back").expect("https");
    let client = Client::new(Url::parse("https://idp.example/authorize").expect("url"), "me", uri);
    let (p, to) = Pending::begin(&client).expect("random");
    let q: BTreeMap<_, _> = to.query_pairs().into_owned().collect();
    assert_eq!((&*q["response_type"], &*q["code_challenge_method"], &*q["redirect_uri"], q["code_challenge"].len()), ("code", "S256", "https://own.example/back", 43));
    let x = p.answered(&q["state"], "c").expect("ours");
    assert!(x.form().iter().any(|(k, v)| *k == "code_verifier" && v.len() == 64) && x.nonce_is(&q["nonce"]) && !x.nonce_is(""));
    let (p, _) = Pending::begin(&client).expect("random");
    assert_eq!(p.answered(&q["state"], "c").expect_err("another's"), OAuthError::State);
    for bad in ["https://*.own.example/", "http://own.example/", "https://own.example/#x", "javascript:x"] { assert!(RedirectUri::parse(bad).is_err(), "{bad}"); }
    assert!(RedirectUri::parse("http://127.0.0.1:9/x").is_ok());
}
#[test]
fn a_weaker_way_does_not_lead_into_an_account_with_a_passkey() {
    let with = |flags| Assertion::checked(1, Flags::of(flags)).expect("present").proof();
    assert!(matches!(with(1), Proof::Touch(_)) && Assertion::checked(1, Flags::of(4)).is_err());
    for weak in [Proof::Password, Proof::Relayable, with(1)] {
        assert!(enter(Enrolled::Passkey, &weak).is_err() && enter(Enrolled::PasswordOnly, &weak).is_ok());
    }
    assert!(enter(Enrolled::Passkey, &with(5)).is_ok());
}
#[test]
fn a_filter_value_stays_a_value_and_an_empty_password_is_none() {
    for (text, filter) in [("*", "(uid=\\2a)"), ("Ann (Ops)", "(uid=Ann \\28Ops\\29)"), ("a\\b\0", "(uid=a\\5cb\\00)"), ("x)(uid=*", "(uid=x\\29\\28uid=\\2a)")] {
        assert_eq!(Filter::equals("uid", text).as_str(), filter);
    }
    assert_eq!(Filter::all(&[Filter::equals("a", "1"), Filter::equals("b", "2")]).as_str(), "(&(a=1)(b=2))");
    for none in ["", " ", "\0", "\t\n"] { assert!(BindPassword::parse(none.into()).is_err(), "{none:?}"); }
    assert_eq!(BindPassword::parse(" p*(".into()).map(|p| p.to_send().to_owned()), Ok(" p*(".into()));
}
