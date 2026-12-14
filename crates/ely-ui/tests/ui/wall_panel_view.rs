//! 1537 WallPanelView: generated from compose; renders and answers its checks.

use ely_nsh_home::{wall_panel_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wall_panel_view().time(25200).scenes(vec!["Leave".into()]).on_scene(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[test]
fn wall_panel_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scene 0").unwrap(), "missing {}; on screen: {:?}", "text:said:scene 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WP_CLOCK".into(), "QV0S0".into()), ("WP_CLOCK_WORDS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("WP_ITEMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("WP_MODES".into(), "QV3S0 | QV3S1".into()), ("WP_READINGS".into(), "QV4S0".into()), ("WP_SCENES".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wall_panel_view().time(25200).scenes(vec!["Leave".into()]).on_scene(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wall_panel_view().time(25200).scenes(vec!["Leave".into()]).on_scene(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[test]
fn wall_panel_view_overrides_copy() {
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
