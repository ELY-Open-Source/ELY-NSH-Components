//! 2228 TaktBoard: generated from compose; renders and answers its checks.

use ely_nsh_industry::{takt_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(takt_board().takt(58).elapsed(40).plan(120).actual(116))))
}

#[test]
fn takt_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Takt remaining 18/").unwrap(), "missing {}; on screen: {:?}", "label:/Takt remaining 18/", app.screen().texts());
    assert!(app.screen().matches("text:-4").unwrap(), "missing {}; on screen: {:?}", "text:-4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TB_LEFT".into(), "QV0S0".into()), ("TB_READOUT".into(), "QV1S0 {value}".into()), ("TB_SCORE".into(), "QV2S0".into()), ("TB_SECONDS".into(), "QV3S0".into()), ("TB_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("TB_USED".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(takt_board().takt(58).elapsed(40).plan(120).actual(116))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(takt_board().takt(58).elapsed(40).plan(120).actual(116))))
}

#[test]
fn takt_board_overrides_copy() {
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
