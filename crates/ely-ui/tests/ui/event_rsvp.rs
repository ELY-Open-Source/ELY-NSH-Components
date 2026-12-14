//! 1910 EventRsvp: generated from compose; renders and answers its checks.

use ely_nsh_social::{event_rsvp};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_rsvp().title("Night ride").on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[test]
fn event_rsvp_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MAYBE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE RSVP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ER_ANSWER".into(), "QV0S0".into()), ("ER_ANSWERS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("ER_GUESTS".into(), "QV2S0".into()), ("ER_NOTE".into(), "QV3S0".into()), ("ER_NOTE_HINT".into(), "QV4S0".into()), ("ER_NO_GUESTS".into(), "QV5S0".into()), ("ER_PEOPLE".into(), "QV6S0".into()), ("ER_RESET".into(), "QV7S0".into()), ("ER_SEND".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_rsvp().title("Night ride").on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_rsvp().title("Night ride").on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[test]
fn event_rsvp_overrides_copy() {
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
