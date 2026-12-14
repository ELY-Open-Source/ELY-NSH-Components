//! 1990 SeasonPicker: generated from compose; renders and answers its checks.

use ely_nsh_media::{season_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_picker().seasons(vec!["Season 1".into(), "Season 2".into()]).years(vec!["2023".into(), "2024".into()]).counts(vec![8, 10]))))
}

#[test]
fn season_picker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/8/").unwrap(), "missing {}; on screen: {:?}", "text:/8/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_COUNT".into(), "QV0S0 {n}".into()), ("SP_HINT".into(), "QV1S0".into()), ("SP_LABEL".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_picker().seasons(vec!["Season 1".into(), "Season 2".into()]).years(vec!["2023".into(), "2024".into()]).counts(vec![8, 10]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_picker().seasons(vec!["Season 1".into(), "Season 2".into()]).years(vec!["2023".into(), "2024".into()]).counts(vec![8, 10]))))
}

#[test]
fn season_picker_overrides_copy() {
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
