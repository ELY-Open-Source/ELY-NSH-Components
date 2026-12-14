//! 2636 SessionReplay: generated from compose; renders and answers its checks.

use ely_nsh_ai::{session_replay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(session_replay().authors(vec!["User".into(), "Agent".into()]).messages(vec!["Book a seat".into(), "Booked 12A".into()]).stamps(vec![2.0, 9.0]).duration(12.0))))
}

#[test]
fn session_replay_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Booked 12A").unwrap(), "missing {}; on screen: {:?}", "text:Booked 12A", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_LOADED".into(), "QV0S0".into()), ("SE_RAIL".into(), "QV1S0".into()), ("SE_TITLE".into(), "QV2S0".into()), ("SE_USER".into(), "QV3S0".into()), ("SE_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 {n} | QV4S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(session_replay().authors(vec!["User".into(), "Agent".into()]).messages(vec!["Book a seat".into(), "Booked 12A".into()]).stamps(vec![2.0, 9.0]).duration(12.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(session_replay().authors(vec!["User".into(), "Agent".into()]).messages(vec!["Book a seat".into(), "Booked 12A".into()]).stamps(vec![2.0, 9.0]).duration(12.0))))
}

#[test]
fn session_replay_overrides_copy() {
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
