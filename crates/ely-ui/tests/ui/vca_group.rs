//! 1306 VcaGroup: generated from compose; renders and answers its checks.

use ely_nsh_audio::{vca_group};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vca_group().name("Drums").members(vec!["Kick".into(), "Snare".into()]).trims(vec!["-3.0 dB".into(), "-6.0 dB".into()]).level(-2.0).on_spill(move || said.set("spill".into())))))
}

#[test]
fn vca_group_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-2.0").unwrap(), "missing {}; on screen: {:?}", "text:-2.0", app.screen().texts());
    app.press("text:SPILL VCA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:spill").unwrap(), "missing {}; on screen: {:?}", "text:said:spill", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VC_LEVEL".into(), "QV0S0".into()), ("VC_MEMBERS".into(), "QV1S0".into()), ("VC_SPILL".into(), "QV2S0".into()), ("VC_UNIT".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vca_group().name("Drums").members(vec!["Kick".into(), "Snare".into()]).trims(vec!["-3.0 dB".into(), "-6.0 dB".into()]).level(-2.0).on_spill(move || said.set("spill".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vca_group().name("Drums").members(vec!["Kick".into(), "Snare".into()]).trims(vec!["-3.0 dB".into(), "-6.0 dB".into()]).level(-2.0).on_spill(move || said.set("spill".into())))))
}

#[test]
fn vca_group_overrides_copy() {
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
