//! 0950 LiveClassroom: generated from compose; renders and answers its checks.

use ely_nsh_education::{live_classroom};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_classroom().title("Algebra 2").names(vec!["Ms Lund".into(), "Omar".into()]).statuses(vec![0, 1]).on_hand(move |b: &bool| said.set(format!("hand {b}").into()))))
}

#[test]
fn live_classroom_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RAISE HAND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hand true").unwrap(), "missing {}; on screen: {:?}", "text:said:hand true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LC_CONTROLS".into(), "QV0S0".into()), ("LC_HAND".into(), "QV1S0".into()), ("LC_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8".into()), ("LC_LABEL".into(), "QV3S0".into()), ("LC_ROSTER".into(), "QV4S0".into()), ("LC_STATUSES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5 {n}".into()), ("LC_TILES".into(), "QV6S0 {name} | QV6S1 {name} | QV6S2 | QV6S3 | QV6S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_classroom().title("Algebra 2").names(vec!["Ms Lund".into(), "Omar".into()]).statuses(vec![0, 1]).on_hand(move |b: &bool| said.set(format!("hand {b}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_classroom().title("Algebra 2").names(vec!["Ms Lund".into(), "Omar".into()]).statuses(vec![0, 1]).on_hand(move |b: &bool| said.set(format!("hand {b}").into()))))
}

#[test]
fn live_classroom_overrides_copy() {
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
