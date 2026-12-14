//! 1294 PanKnob: generated from compose; renders and answers its checks.

use ely_nsh_audio::{pan_knob};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pan_knob().name("Pan").value(-0.3).on_change(move |v: &f32| said.set(format!("pan {v}").into())))))
}

#[test]
fn pan_knob_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CENTER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pan 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pan 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PK_CENTER".into(), "QV0S0".into()), ("PK_POSITION".into(), "QV1S0".into()), ("PK_SIDES".into(), "QV2S0 | QV2S1 | QV2S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pan_knob().name("Pan").value(-0.3).on_change(move |v: &f32| said.set(format!("pan {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pan_knob().name("Pan").value(-0.3).on_change(move |v: &f32| said.set(format!("pan {v}").into())))))
}

#[test]
fn pan_knob_overrides_copy() {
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
