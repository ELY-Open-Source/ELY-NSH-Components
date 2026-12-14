//! 1321 DrumKitPads: generated from compose; renders and answers its checks.

use ely_nsh_audio::{drum_kit_pads};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_kit_pads().kits(vec!["808".into()]).pads(vec!["Kick".into(), "Snare".into()]))))
}

#[test]
fn drum_kit_pads_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/snare/i").unwrap(), "missing {}; on screen: {:?}", "text:/snare/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DK_BARS".into(), "QV0S0 | QV0S1 {bars} {total}".into()), ("DK_CHECKED".into(), "QV1S0 {item}".into()), ("DK_KIT".into(), "QV2S0".into()), ("DK_PICK".into(), "QV3S0".into()), ("DK_VELOCITY".into(), "QV4S0".into()), ("DK_WORDS".into(), "QV5S0 {value} | QV5S1 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_kit_pads().kits(vec!["808".into()]).pads(vec!["Kick".into(), "Snare".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_kit_pads().kits(vec!["808".into()]).pads(vec!["Kick".into(), "Snare".into()]))))
}

#[test]
fn drum_kit_pads_overrides_copy() {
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
