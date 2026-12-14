//! 0584 SecureMessageInbox: generated from compose; renders and answers its checks.

use ely_nsh_banking::{secure_message_inbox};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(secure_message_inbox().subjects(vec!["CARD DELIVERY".into()]).previews(vec!["It ships today.".into()]).on_compose(move || said.set("compose".into())))))
}

#[test]
fn secure_message_inbox_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:It ships today.").unwrap(), "missing {}; on screen: {:?}", "text:It ships today.", app.screen().texts());
    app.press("text:NEW MESSAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:compose").unwrap(), "missing {}; on screen: {:?}", "text:said:compose", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_COMPOSE".into(), "QV0S0".into()), ("SM_LABEL".into(), "QV1S0".into()), ("SM_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {n} | QV2S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(secure_message_inbox().subjects(vec!["CARD DELIVERY".into()]).previews(vec!["It ships today.".into()]).on_compose(move || said.set("compose".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(secure_message_inbox().subjects(vec!["CARD DELIVERY".into()]).previews(vec!["It ships today.".into()]).on_compose(move || said.set("compose".into())))))
}

#[test]
fn secure_message_inbox_overrides_copy() {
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
