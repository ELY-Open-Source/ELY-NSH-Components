//! 0516 CardLimitsPanel: generated from compose; renders and answers its checks.

use ely_nsh_banking::{card_limits_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_limits_panel().values(vec![500.0, 200.0, 300.0]).ceilings(vec![5000.0, 1000.0, 3000.0]).on_save(move |l: &Vec<f64>| said.set(format!("save {}", l.len()).into()))))
}

#[test]
fn card_limits_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:500").unwrap(), "missing {}; on screen: {:?}", "text:500", app.screen().texts());
    app.press("text:SAVE LIMITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 3").unwrap(), "missing {}; on screen: {:?}", "text:said:save 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_NAMES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CL_SAVE".into(), "QV1S0".into()), ("CL_TITLE".into(), "QV2S0".into()), ("CL_VALUE".into(), "QV3S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_limits_panel().values(vec![500.0, 200.0, 300.0]).ceilings(vec![5000.0, 1000.0, 3000.0]).on_save(move |l: &Vec<f64>| said.set(format!("save {}", l.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_limits_panel().values(vec![500.0, 200.0, 300.0]).ceilings(vec![5000.0, 1000.0, 3000.0]).on_save(move |l: &Vec<f64>| said.set(format!("save {}", l.len()).into()))))
}

#[test]
fn card_limits_panel_overrides_copy() {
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
