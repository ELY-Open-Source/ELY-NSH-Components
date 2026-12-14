//! 2261 AlarmList: generated from compose; renders and answers its checks.

use ely_nsh_industry::{alarm_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_list().rows(vec![vec!["10:42".into(), "TI-201".into(), "High temperature".into(), "High".into(), "Active".into()]]).counts(vec!["3".into(), "1".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn alarm_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TI-201").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("AL_COUNTS".into(), "QV1S0".into()), ("AL_COUNT_NAMES".into(), "QV2S0 | QV2S1".into()), ("AL_EMPTY".into(), "QV3S0".into()), ("AL_FILTER".into(), "QV4S0".into()), ("AL_PRIORITIES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("AL_SORT".into(), "QV6S0 {column}".into()), ("AL_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_list().rows(vec![vec!["10:42".into(), "TI-201".into(), "High temperature".into(), "High".into(), "Active".into()]]).counts(vec!["3".into(), "1".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_list().rows(vec![vec!["10:42".into(), "TI-201".into(), "High temperature".into(), "High".into(), "Active".into()]]).counts(vec!["3".into(), "1".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn alarm_list_overrides_copy() {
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
