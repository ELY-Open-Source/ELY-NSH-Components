//! 2263 AlarmAcknowledge: generated from compose; renders and answers its checks.

use ely_nsh_industry::{alarm_acknowledge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_acknowledge().alarms(vec!["TI-201 High".into(), "PT-114 Low".into()]).times(vec!["10:42".into(), "10:44".into()]))))
}

#[test]
fn alarm_acknowledge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
    app.press("label:PT-114 Low").unwrap();
    assert!(app.settle(), "the app never settled");
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AK_ALARMS".into(), "QV0S0".into()), ("AK_COMMENT".into(), "QV1S0".into()), ("AK_COMMENT_HINT".into(), "QV2S0".into()), ("AK_HOLD".into(), "QV3S0".into()), ("AK_TITLE".into(), "QV4S0".into()), ("AK_WAITING".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_acknowledge().alarms(vec!["TI-201 High".into(), "PT-114 Low".into()]).times(vec!["10:42".into(), "10:44".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_acknowledge().alarms(vec!["TI-201 High".into(), "PT-114 Low".into()]).times(vec!["10:42".into(), "10:44".into()]))))
}

#[test]
fn alarm_acknowledge_overrides_copy() {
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
