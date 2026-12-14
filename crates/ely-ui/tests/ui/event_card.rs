//! 1909 EventCard: generated from compose; renders and answers its checks.

use ely_nsh_social::{event_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_card().title("Night ride").date("DEC 12").on_rsvp(move || said.set("rsvp".into())))))
}

#[test]
fn event_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RSVP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rsvp").unwrap(), "missing {}; on screen: {:?}", "text:said:rsvp", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_DATE".into(), "QV0S0".into()), ("EC_GOING".into(), "QV1S0 {n}".into()), ("EC_MORE".into(), "QV2S0 {n}".into()), ("EC_OPEN".into(), "QV3S0".into()), ("EC_OVERFLOW".into(), "QV4S0 {n}".into()), ("EC_RSVP".into(), "QV5S0".into()), ("EC_TERMS".into(), "QV6S0 | QV6S1".into()), ("EC_WHO".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_card().title("Night ride").date("DEC 12").on_rsvp(move || said.set("rsvp".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_card().title("Night ride").date("DEC 12").on_rsvp(move || said.set("rsvp".into())))))
}

#[test]
fn event_card_overrides_copy() {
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
