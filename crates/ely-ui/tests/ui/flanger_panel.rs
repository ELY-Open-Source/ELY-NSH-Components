//! 1359 FlangerPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{flanger_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flanger_panel().samples(vec![0.0, 1.0, 0.0, -1.0]).rate(0.0).delay(0.3).feedback(0.6).on_negative(move |v: &bool| said.set(format!("neg {v}").into())))))
}

#[test]
fn flanger_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Invert feedback").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:neg true").unwrap(), "missing {}; on screen: {:?}", "text:said:neg true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FL_NEGATIVE".into(), "QV0S0".into()), ("FL_NEGATIVE_HINT".into(), "QV1S0".into()), ("FL_OFF".into(), "QV2S0".into()), ("FL_ON".into(), "QV3S0".into()), ("FL_RINGS".into(), "QV4S0 | QV4S1 | QV4S2 {outer} {inner}".into()), ("FL_SWEEP".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flanger_panel().samples(vec![0.0, 1.0, 0.0, -1.0]).rate(0.0).delay(0.3).feedback(0.6).on_negative(move |v: &bool| said.set(format!("neg {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flanger_panel().samples(vec![0.0, 1.0, 0.0, -1.0]).rate(0.0).delay(0.3).feedback(0.6).on_negative(move |v: &bool| said.set(format!("neg {v}").into())))))
}

#[test]
fn flanger_panel_overrides_copy() {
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
