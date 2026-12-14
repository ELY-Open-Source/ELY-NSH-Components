//! 1356 SaturationPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{saturation_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(saturation_panel().kinds(vec!["Tape".into(), "Tube".into()]).drive(6.0).samples(vec![0.0, 0.9, -0.9]).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn saturation_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:6.0").unwrap(), "missing {}; on screen: {:?}", "text:6.0", app.screen().texts());
    app.press("text:/tube/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kind 1").unwrap(), "missing {}; on screen: {:?}", "text:said:kind 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_DRIVE".into(), "QV0S0".into()), ("SA_FIGURE".into(), "QV1S0".into()), ("SA_KIND".into(), "QV2S0".into()), ("SA_SHAPE".into(), "QV3S0".into()), ("SA_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(saturation_panel().kinds(vec!["Tape".into(), "Tube".into()]).drive(6.0).samples(vec![0.0, 0.9, -0.9]).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(saturation_panel().kinds(vec!["Tape".into(), "Tube".into()]).drive(6.0).samples(vec![0.0, 0.9, -0.9]).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn saturation_panel_overrides_copy() {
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
