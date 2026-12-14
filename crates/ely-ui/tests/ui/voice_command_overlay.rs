//! 1668 VoiceCommandOverlay: generated from compose; renders and answers its checks.

use ely_nsh_car::{voice_command_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(voice_command_overlay().open(true).heard("Navigate to")))
}

#[test]
fn voice_command_overlay_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/navigate to/i").unwrap(), "missing {}; on screen: {:?}", "text:/navigate to/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VC_IDEAS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("VC_LISTENING".into(), "QV1S0".into()), ("VC_NAME".into(), "QV2S0".into()), ("VC_STOP".into(), "QV3S0".into()), ("VC_TRY".into(), "QV4S0".into()), ("VC_WORDS".into(), "QV5S0 {name} | QV5S1 {a} {b} | QV5S2 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(voice_command_overlay().open(true).heard("Navigate to")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(voice_command_overlay().open(true).heard("Navigate to")))
}

#[test]
fn voice_command_overlay_overrides_copy() {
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
