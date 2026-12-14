//! 2359 BidCurveEditor: generated from compose; renders and answers its checks.

use ely_nsh_energy::{bid_curve_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bid_curve_editor().points(vec![0.0, 0.1, 1.0, 0.9]).on_submit(move |p: &Vec<f64>| said.set(format!("submit {}", p.len()).into())))))
}

#[test]
fn bid_curve_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT CURVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit 4").unwrap(), "missing {}; on screen: {:?}", "text:said:submit 4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BC_CURVE".into(), "QV0S0".into()), ("BC_PRESETS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("BC_SUBMIT".into(), "QV2S0".into()), ("BC_TITLE".into(), "QV3S0".into()), ("BC_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bid_curve_editor().points(vec![0.0, 0.1, 1.0, 0.9]).on_submit(move |p: &Vec<f64>| said.set(format!("submit {}", p.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bid_curve_editor().points(vec![0.0, 0.1, 1.0, 0.9]).on_submit(move |p: &Vec<f64>| said.set(format!("submit {}", p.len()).into())))))
}

#[test]
fn bid_curve_editor_overrides_copy() {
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
