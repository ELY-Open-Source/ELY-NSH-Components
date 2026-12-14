//! 1450 WhiteBalanceSelector: generated from compose; renders and answers its checks.

use ely_nsh_video::{white_balance_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(white_balance_selector().presets(vec!["Daylight".into(), "Tungsten".into()]).kelvin(5600.0))))
}

#[test]
fn white_balance_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/5600/").unwrap(), "missing {}; on screen: {:?}", "text:/5600/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WB_K".into(), "QV0S0 {value}".into()), ("WB_KELVIN".into(), "QV1S0".into()), ("WB_PRESETS".into(), "QV2S0".into()), ("WB_WORDS".into(), "QV3S0 | QV3S1 {mode}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(white_balance_selector().presets(vec!["Daylight".into(), "Tungsten".into()]).kelvin(5600.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(white_balance_selector().presets(vec!["Daylight".into(), "Tungsten".into()]).kelvin(5600.0))))
}

#[test]
fn white_balance_selector_overrides_copy() {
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
