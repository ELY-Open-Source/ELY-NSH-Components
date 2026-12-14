//! 0403 EquityCurve: generated from compose; renders and answers its checks.

use ely_nsh_finance::{equity_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(equity_curve().equity(vec![100.0, 110.0]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn equity_curve_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total return +10.00 %").unwrap(), "missing {}; on screen: {:?}", "label:Total return +10.00 %", app.screen().texts());
    app.press("text:6M").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 2").unwrap(), "missing {}; on screen: {:?}", "text:said:period 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_PERCENT".into(), "QV0S0".into()), ("EC_PERIOD".into(), "QV1S0".into()), ("EC_PERIODS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("EC_RETURN".into(), "QV3S0".into()), ("EC_SERIES".into(), "QV4S0 | QV4S1".into()), ("EC_TITLE".into(), "QV5S0".into()), ("EC_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(equity_curve().equity(vec![100.0, 110.0]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(equity_curve().equity(vec![100.0, 110.0]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn equity_curve_overrides_copy() {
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
