//! 1544 TwoWayTalk: generated from compose; renders and answers its checks.

use ely_nsh_home::{two_way_talk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_way_talk().name("Front door").on_end(move || said.set("end".into())))))
}

#[test]
fn two_way_talk_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/End/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TT_LABEL".into(), "QV0S0".into()), ("TT_LIVE".into(), "QV1S0".into()), ("TT_PAUSE".into(), "QV2S0".into()), ("TT_PAUSED".into(), "QV3S0".into()), ("TT_PLAY".into(), "QV4S0".into()), ("TT_TIME".into(), "QV5S0 {t}".into()), ("TT_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_way_talk().name("Front door").on_end(move || said.set("end".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_way_talk().name("Front door").on_end(move || said.set("end".into())))))
}

#[test]
fn two_way_talk_overrides_copy() {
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
