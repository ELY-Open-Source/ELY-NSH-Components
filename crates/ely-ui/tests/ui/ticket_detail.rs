//! 1146 TicketDetail: generated from compose; renders and answers its checks.

use ely_nsh_saas::{ticket_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(ticket_detail().subject("Cannot log in").requester(vec!["Ana".into(), "ana@acme.io".into(), "Team".into()]).authors(vec!["Ana".into()]).messages(vec!["Locked out".into()]).times(vec!["09:12".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[test]
fn ticket_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ana@acme.io").unwrap(), "missing {}; on screen: {:?}", "text:ana@acme.io", app.screen().texts());
    app.press("text:RESOLVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TK_CHECKED".into(), "QV0S0 {item}".into()), ("TK_REQUESTER".into(), "QV1S0".into()), ("TK_STATUS".into(), "QV2S0".into()), ("TK_STATUSES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("TK_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("TK_THREAD".into(), "QV5S0".into()), ("TK_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(ticket_detail().subject("Cannot log in").requester(vec!["Ana".into(), "ana@acme.io".into(), "Team".into()]).authors(vec!["Ana".into()]).messages(vec!["Locked out".into()]).times(vec!["09:12".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(ticket_detail().subject("Cannot log in").requester(vec!["Ana".into(), "ana@acme.io".into(), "Team".into()]).authors(vec!["Ana".into()]).messages(vec!["Locked out".into()]).times(vec!["09:12".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[test]
fn ticket_detail_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
