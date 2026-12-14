//! 1338 ChopGrid: generated from compose; renders and answers its checks.

use ely_nsh_audio::{chop_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chop_grid().peaks(vec![0.9, 0.2, 0.7, 0.3]).cuts(vec![0.25, 0.5, 0.75]).duration(2.0))))
}

#[test]
fn chop_grid_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/4/").unwrap(), "missing {}; on screen: {:?}", "label:/4/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CG_MODES".into(), "QV0S0 | QV0S1".into()), ("CG_PAD_WORDS".into(), "QV1S0 {value} | QV1S1 {name}".into()), ("CG_SLICE".into(), "QV2S0 {n}".into()), ("CG_SLICER".into(), "QV3S0".into()), ("CG_WORDS".into(), "QV4S0 {n} | QV4S1 {n} | QV4S2 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chop_grid().peaks(vec![0.9, 0.2, 0.7, 0.3]).cuts(vec![0.25, 0.5, 0.75]).duration(2.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chop_grid().peaks(vec![0.9, 0.2, 0.7, 0.3]).cuts(vec![0.25, 0.5, 0.75]).duration(2.0))))
}

#[test]
fn chop_grid_overrides_copy() {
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
