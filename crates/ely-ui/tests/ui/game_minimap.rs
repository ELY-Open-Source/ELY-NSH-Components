//! 2076 GameMinimap: generated from compose; renders and answers its checks.

use ely_nsh_game::{game_minimap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_minimap().zoom(1).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[test]
fn game_minimap_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Zoom in minimap").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 2").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MM_IN".into(), "QV0S0".into()), ("MM_KINDS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("MM_LABEL".into(), "QV2S0".into()), ("MM_OUT".into(), "QV3S0".into()), ("MM_UNITS".into(), "QV4S0 | QV4S1".into()), ("MM_ZOOM".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_minimap().zoom(1).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_minimap().zoom(1).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[test]
fn game_minimap_overrides_copy() {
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
