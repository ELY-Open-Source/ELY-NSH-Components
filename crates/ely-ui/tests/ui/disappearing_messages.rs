//! 1940 DisappearingMessages: generated from compose; renders and answers its checks.

use ely_nsh_social::{disappearing_messages};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(disappearing_messages().on_change(move |v: &bool| said.set(format!("timer {v}").into())))))
}

#[test]
fn disappearing_messages_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Disappearing timer").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:timer true").unwrap(), "missing {}; on screen: {:?}", "text:said:timer true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DM_COLUMN".into(), "QV0S0".into()), ("DM_LABEL".into(), "QV1S0".into()), ("DM_META".into(), "QV2S0".into()), ("DM_NOTE".into(), "QV3S0".into()), ("DM_NOTE_TITLE".into(), "QV4S0".into()), ("DM_OFF".into(), "QV5S0".into()), ("DM_ON".into(), "QV6S0".into()), ("DM_SPAN".into(), "QV7S0".into()), ("DM_SPANS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("DM_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(disappearing_messages().on_change(move |v: &bool| said.set(format!("timer {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(disappearing_messages().on_change(move |v: &bool| said.set(format!("timer {v}").into())))))
}

#[test]
fn disappearing_messages_overrides_copy() {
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
