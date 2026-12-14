//! 1287 SceneLauncher: generated from compose; renders and answers its checks.

use ely_nsh_audio::{scene_launcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scene_launcher().scenes(vec!["Intro".into(), "Chorus".into()]).tempos(vec![120.0, 128.0]).meters(vec!["4/4".into(), "4/4".into()]).on_launch(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[test]
fn scene_launcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHORUS >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scene 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scene 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_IDLE".into(), "QV0S0".into()), ("SL_META".into(), "QV1S0 {tempo} {meter}".into()), ("SL_PLAYING".into(), "QV2S0".into()), ("SL_STOP".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scene_launcher().scenes(vec!["Intro".into(), "Chorus".into()]).tempos(vec![120.0, 128.0]).meters(vec!["4/4".into(), "4/4".into()]).on_launch(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scene_launcher().scenes(vec!["Intro".into(), "Chorus".into()]).tempos(vec![120.0, 128.0]).meters(vec!["4/4".into(), "4/4".into()]).on_launch(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[test]
fn scene_launcher_overrides_copy() {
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
