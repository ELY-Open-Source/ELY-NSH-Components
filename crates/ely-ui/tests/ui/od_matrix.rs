//! 2486 OdMatrix: generated from compose; renders and answers its checks.

use ely_nsh_gov::{od_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(od_matrix().zones(vec!["North".into(), "Centre".into()]).trips(vec![vec![0.0, 1200.0], vec![900.0, 0.0]]))))
}

#[test]
fn od_matrix_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^1200$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^1200$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Centre$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Centre$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OD_DEST".into(), "QV0S0".into()), ("OD_FLOWS".into(), "QV1S0".into()), ("OD_FROM".into(), "QV2S0".into()), ("OD_TABLE".into(), "QV3S0".into()), ("OD_TO".into(), "QV4S0 {zone}".into()), ("OD_TOTAL".into(), "QV5S0".into()), ("OD_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(od_matrix().zones(vec!["North".into(), "Centre".into()]).trips(vec![vec![0.0, 1200.0], vec![900.0, 0.0]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(od_matrix().zones(vec!["North".into(), "Centre".into()]).trips(vec![vec![0.0, 1200.0], vec![900.0, 0.0]]))))
}

#[test]
fn od_matrix_overrides_copy() {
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
