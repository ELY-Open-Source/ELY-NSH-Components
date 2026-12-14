//! 2167 TilePalette: generated from compose; renders and answers its checks.

use ely_nsh_game::{tile_palette};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tile_palette().tiles(vec!["Grass".into(), "Sand".into()]).sets(vec!["Field".into()]))))
}

#[test]
fn tile_palette_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NONE SELECTED").unwrap(), "missing {}; on screen: {:?}", "text:NONE SELECTED", app.screen().texts());
    assert!(app.screen().matches("text:TILE PALETTE").unwrap(), "missing {}; on screen: {:?}", "text:TILE PALETTE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_HAND".into(), "QV0S0 {tile}".into()), ("TP_NONE".into(), "QV1S0".into()), ("TP_TITLE".into(), "QV2S0".into()), ("TP_WORDS".into(), "QV3S0 {name} {bank} | QV3S1 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tile_palette().tiles(vec!["Grass".into(), "Sand".into()]).sets(vec!["Field".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tile_palette().tiles(vec!["Grass".into(), "Sand".into()]).sets(vec!["Field".into()]))))
}

#[test]
fn tile_palette_overrides_copy() {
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
