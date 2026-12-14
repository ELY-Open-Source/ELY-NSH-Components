//! 1478 CaptionEditor: generated from compose; renders and answers its checks.

use ely_nsh_video::{caption_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(caption_editor().tracks(vec!["English".into()]).cues(vec!["Morning on the pier.".into(), "The boats go out.".into()]).times(vec![0.0, 4.0]).at(5.0).on_cue(move |k: &u32| said.set(format!("cue {k}").into())))))
}

#[test]
fn caption_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MERGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cue 1").unwrap(), "missing {}; on screen: {:?}", "text:said:cue 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CE_ACTIONS".into(), "QV0S0".into()), ("CE_CUE".into(), "QV1S0".into()), ("CE_KEYS".into(), "QV2S0 | QV2S1".into()), ("CE_OFF".into(), "QV3S0".into()), ("CE_TRACKS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(caption_editor().tracks(vec!["English".into()]).cues(vec!["Morning on the pier.".into(), "The boats go out.".into()]).times(vec![0.0, 4.0]).at(5.0).on_cue(move |k: &u32| said.set(format!("cue {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(caption_editor().tracks(vec!["English".into()]).cues(vec!["Morning on the pier.".into(), "The boats go out.".into()]).times(vec![0.0, 4.0]).at(5.0).on_cue(move |k: &u32| said.set(format!("cue {k}").into())))))
}

#[test]
fn caption_editor_overrides_copy() {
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
