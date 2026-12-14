//! 1361 ParametricEq: generated from compose; renders and answers its checks.

use ely_nsh_audio::{parametric_eq};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parametric_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).widths(vec![0.7, 1.4, 2.5, 0.7]))))
}

#[test]
fn parametric_eq_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH MID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:2.50").unwrap(), "missing {}; on screen: {:?}", "text:2.50", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PE_BAND".into(), "QV0S0".into()), ("PE_CURVE".into(), "QV1S0".into()), ("PE_FACTS".into(), "QV2S0".into()), ("PE_Q".into(), "QV3S0".into()), ("PE_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("PE_WORDS".into(), "QV5S0 {band} {freq} {gain} | QV5S1 | QV5S2 {band}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parametric_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).widths(vec![0.7, 1.4, 2.5, 0.7]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parametric_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).widths(vec![0.7, 1.4, 2.5, 0.7]))))
}

#[test]
fn parametric_eq_overrides_copy() {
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
