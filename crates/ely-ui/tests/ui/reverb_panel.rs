//! 1350 ReverbPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{reverb_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reverb_panel().rooms(vec!["Plate".into(), "Hall".into()]).space(0.5).decay(0.4).predelay(20.0).mix(0.3).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn reverb_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/hall/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:room 1").unwrap(), "missing {}; on screen: {:?}", "text:said:room 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RV_MIX".into(), "QV0S0".into()), ("RV_MS".into(), "QV1S0 {value}".into()), ("RV_PREDELAY".into(), "QV2S0".into()), ("RV_RINGS".into(), "QV3S0 | QV3S1 | QV3S2 {outer} {inner}".into()), ("RV_ROOM".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reverb_panel().rooms(vec!["Plate".into(), "Hall".into()]).space(0.5).decay(0.4).predelay(20.0).mix(0.3).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reverb_panel().rooms(vec!["Plate".into(), "Hall".into()]).space(0.5).decay(0.4).predelay(20.0).mix(0.3).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn reverb_panel_overrides_copy() {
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
