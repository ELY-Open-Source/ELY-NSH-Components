//! 2299 GridSingleLine: generated from compose; renders and answers its checks.

use ely_nsh_energy::{grid_single_line};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_single_line().buses(vec!["North 220".into(), "South 110".into()]).voltages(vec!["221.4 kV".into(), "109.8 kV".into()]))))
}

#[test]
fn grid_single_line_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:221.4 kV").unwrap(), "missing {}; on screen: {:?}", "text:221.4 kV", app.screen().texts());
    assert!(app.screen().matches("text:109.8 kV").unwrap(), "missing {}; on screen: {:?}", "text:109.8 kV", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GL_BUSES".into(), "QV0S0".into()), ("GL_PORTS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("GL_TITLE".into(), "QV2S0".into()), ("GL_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_single_line().buses(vec!["North 220".into(), "South 110".into()]).voltages(vec!["221.4 kV".into(), "109.8 kV".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_single_line().buses(vec!["North 220".into(), "South 110".into()]).voltages(vec!["221.4 kV".into(), "109.8 kV".into()]))))
}

#[test]
fn grid_single_line_overrides_copy() {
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
