//! 2288 PeakShaving: generated from compose; renders and answers its checks.

use ely_nsh_industry::{peak_shaving};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_shaving().ticks(vec!["10".into(), "11".into()]).demand(vec![900.0, 1400.0]).target(1200.0).charge("64"))))
}

#[test]
fn peak_shaving_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Peak shaving Active/").unwrap(), "missing {}; on screen: {:?}", "label:/Peak shaving Active/", app.screen().texts());
    assert!(app.screen().matches("label:/Battery charge 64/").unwrap(), "missing {}; on screen: {:?}", "label:/Battery charge 64/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PK_BATTERY".into(), "QV0S0".into()), ("PK_FORMAT".into(), "QV1S0 {value}".into()), ("PK_KW".into(), "QV2S0".into()), ("PK_OFF".into(), "QV3S0".into()), ("PK_ON".into(), "QV4S0".into()), ("PK_PERCENT".into(), "QV5S0".into()), ("PK_SERIES".into(), "QV6S0 | QV6S1".into()), ("PK_SHAVING".into(), "QV7S0".into()), ("PK_TARGET".into(), "QV8S0".into()), ("PK_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_shaving().ticks(vec!["10".into(), "11".into()]).demand(vec![900.0, 1400.0]).target(1200.0).charge("64"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_shaving().ticks(vec!["10".into(), "11".into()]).demand(vec![900.0, 1400.0]).target(1200.0).charge("64"))))
}

#[test]
fn peak_shaving_overrides_copy() {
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
