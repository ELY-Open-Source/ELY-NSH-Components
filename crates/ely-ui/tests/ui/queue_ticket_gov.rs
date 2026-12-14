//! 2420 QueueTicketGov: generated from compose; renders and answers its checks.

use ely_nsh_gov::{queue_ticket_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(queue_ticket_gov().number("A027").ahead(4).wait("12 min").window("Window 6").called(true))))
}

#[test]
fn queue_ticket_gov_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^12 min$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^12 min$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Window 6$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Window 6$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Now serving Proceed to counter/i").unwrap(), "missing {}; on screen: {:?}", "label:/Now serving Proceed to counter/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QT_AHEAD".into(), "QV0S0".into()), ("QT_CALLED".into(), "QV1S0".into()), ("QT_GO".into(), "QV2S0".into()), ("QT_LEAVE".into(), "QV3S0".into()), ("QT_LEAVE_ASK".into(), "QV4S0".into()), ("QT_LEFT".into(), "QV5S0".into()), ("QT_META".into(), "QV6S0".into()), ("QT_NO".into(), "QV7S0".into()), ("QT_NUMBER".into(), "QV8S0".into()), ("QT_TERMS".into(), "QV9S0 | QV9S1".into()), ("QT_TITLE".into(), "QV10S0".into()), ("QT_WAITING".into(), "QV11S0".into()), ("QT_WHERE".into(), "QV12S0".into()), ("QT_YES".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(queue_ticket_gov().number("A027").ahead(4).wait("12 min").window("Window 6").called(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(queue_ticket_gov().number("A027").ahead(4).wait("12 min").window("Window 6").called(true))))
}

#[test]
fn queue_ticket_gov_overrides_copy() {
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
