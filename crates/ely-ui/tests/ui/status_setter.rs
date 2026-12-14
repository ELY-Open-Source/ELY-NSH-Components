//! 1892 StatusSetter: generated from compose; renders and answers its checks.

use ely_nsh_social::{status_setter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(status_setter().status("Heads down").on_clear(move || said.set("clear".into())))))
}

#[test]
fn status_setter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_AFTER".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("SS_CLEAR".into(), "QV1S0".into()), ("SS_CLEARS".into(), "QV2S0".into()), ("SS_DEFAULT_EMOJI".into(), "QV3S0".into()), ("SS_EMOJI_HINT".into(), "QV4S0".into()), ("SS_FIND".into(), "QV5S0".into()), ("SS_GROUPS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9".into()), ("SS_HINT".into(), "QV7S0".into()), ("SS_LABEL".into(), "QV8S0".into()), ("SS_PICK".into(), "QV9S0".into()), ("SS_PICK_WORDS".into(), "QV10S0 {query} | QV10S1".into()), ("SS_PRESENCE".into(), "QV11S0".into()), ("SS_SET".into(), "QV12S0".into()), ("SS_STATES".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(status_setter().status("Heads down").on_clear(move || said.set("clear".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(status_setter().status("Heads down").on_clear(move || said.set("clear".into())))))
}

#[test]
fn status_setter_overrides_copy() {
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
