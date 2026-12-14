//! 1358 PhaserPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{phaser_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(phaser_panel().motion(vec![0.3, 0.6]).feedback(0.5).on_stages(move |i: &u32| said.set(format!("stages {i}").into())))))
}

#[test]
fn phaser_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:6").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stages 2").unwrap(), "missing {}; on screen: {:?}", "text:said:stages 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_FEEDBACK".into(), "QV0S0".into()), ("PH_MODES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PH_PAD".into(), "QV2S0".into()), ("PH_READOUT".into(), "QV3S0 {value}".into()), ("PH_STAGES".into(), "QV4S0".into()), ("PH_STAGE_COUNTS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("PH_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 {x} {y} | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(phaser_panel().motion(vec![0.3, 0.6]).feedback(0.5).on_stages(move |i: &u32| said.set(format!("stages {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(phaser_panel().motion(vec![0.3, 0.6]).feedback(0.5).on_stages(move |i: &u32| said.set(format!("stages {i}").into())))))
}

#[test]
fn phaser_panel_overrides_copy() {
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
