//! 2100 SubtitleSettings: generated from compose; renders and answers its checks.

use ely_nsh_game::{subtitle_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subtitle_settings().sample("Hold the line.").on_scale(move |i: &u32| said.set(format!("size {i}").into())))))
}

#[test]
fn subtitle_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LARGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:size 2").unwrap(), "missing {}; on screen: {:?}", "text:said:size 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_BACKING".into(), "QV0S0".into()), ("SU_OFF".into(), "QV1S0".into()), ("SU_OPTIONS".into(), "QV2S0".into()), ("SU_OPTION_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("SU_PERCENT".into(), "QV4S0 {value}".into()), ("SU_PREVIEW".into(), "QV5S0".into()), ("SU_SIZE".into(), "QV6S0".into()), ("SU_SIZES".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("SU_TRACKS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subtitle_settings().sample("Hold the line.").on_scale(move |i: &u32| said.set(format!("size {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subtitle_settings().sample("Hold the line.").on_scale(move |i: &u32| said.set(format!("size {i}").into())))))
}

#[test]
fn subtitle_settings_overrides_copy() {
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
