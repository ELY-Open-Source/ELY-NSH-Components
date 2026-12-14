//! 2331 DegradationTrend: generated from compose; renders and answers its checks.

use ely_nsh_energy::{degradation_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(degradation_trend().rate(-0.62).years(vec!["2024".into()]).measured(vec![96.0]).warranty(vec![97.0]))))
}

#[test]
fn degradation_trend_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Below warranty floor$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Below warranty floor$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DG_BELOW".into(), "QV0S0".into()), ("DG_BELOW_BODY".into(), "QV1S0".into()), ("DG_PERCENT".into(), "QV2S0".into()), ("DG_PER_YEAR".into(), "QV3S0".into()), ("DG_RATE".into(), "QV4S0".into()), ("DG_SERIES".into(), "QV5S0 | QV5S1".into()), ("DG_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(degradation_trend().rate(-0.62).years(vec!["2024".into()]).measured(vec![96.0]).warranty(vec![97.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(degradation_trend().rate(-0.62).years(vec!["2024".into()]).measured(vec![96.0]).warranty(vec![97.0]))))
}

#[test]
fn degradation_trend_overrides_copy() {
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
