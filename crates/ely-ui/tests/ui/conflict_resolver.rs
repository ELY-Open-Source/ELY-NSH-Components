//! 1171 ConflictResolver: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{conflict_resolver};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(conflict_resolver().path("a.rs").ours(vec!["let x = 1;".into()]).theirs(vec!["let x = 2;".into()]).on_resolve(move |e: &ely_nsh_devtools::ConflictResolverEvent| { let ely_nsh_devtools::ConflictResolverEvent::Resolve(c, t) = e; said.set(format!("resolve {c} {}", t.lines().count()).into()) }))))
}

#[test]
fn conflict_resolver_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Keep both").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:MARK RESOLVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve 2 2").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve 2 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_CHOICES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CR_COUNTS".into(), "QV1S0 {n} | QV1S1 {n}".into()), ("CR_EDITOR_WORDS".into(), "QV2S0 {line} {col} | QV2S1 | QV2S2 | QV2S3".into()), ("CR_KEEP".into(), "QV3S0".into()), ("CR_LABEL".into(), "QV4S0".into()), ("CR_MARK".into(), "QV5S0".into()), ("CR_META".into(), "QV6S0".into()), ("CR_MODES".into(), "QV7S0 | QV7S1".into()), ("CR_RESULT".into(), "QV8S0".into()), ("CR_SIDES".into(), "QV9S0 | QV9S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(conflict_resolver().path("a.rs").ours(vec!["let x = 1;".into()]).theirs(vec!["let x = 2;".into()]).on_resolve(move |e: &ely_nsh_devtools::ConflictResolverEvent| { let ely_nsh_devtools::ConflictResolverEvent::Resolve(c, t) = e; said.set(format!("resolve {c} {}", t.lines().count()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(conflict_resolver().path("a.rs").ours(vec!["let x = 1;".into()]).theirs(vec!["let x = 2;".into()]).on_resolve(move |e: &ely_nsh_devtools::ConflictResolverEvent| { let ely_nsh_devtools::ConflictResolverEvent::Resolve(c, t) = e; said.set(format!("resolve {c} {}", t.lines().count()).into()) }))))
}

#[test]
fn conflict_resolver_overrides_copy() {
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
