//! 2542 VoiceModeOrb: generated from compose; renders and answers its checks.

use ely_nsh_ai::{voice_mode_orb};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_mode_orb().samples(vec![0.0, 0.8, -0.6, 0.2]).level(0.6).phase(2).on_end(move || said.set("end".into())))))
}

#[test]
fn voice_mode_orb_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:END VOICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VO_END".into(), "QV0S0".into()), ("VO_HINT".into(), "QV1S0".into()), ("VO_LEVEL".into(), "QV2S0".into()), ("VO_MUTE".into(), "QV3S0".into()), ("VO_PHASES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("VO_READOUT".into(), "QV5S0 {value}".into()), ("VO_RING".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("VO_WAVE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_mode_orb().samples(vec![0.0, 0.8, -0.6, 0.2]).level(0.6).phase(2).on_end(move || said.set("end".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_mode_orb().samples(vec![0.0, 0.8, -0.6, 0.2]).level(0.6).phase(2).on_end(move || said.set("end".into())))))
}

#[test]
fn voice_mode_orb_overrides_copy() {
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
