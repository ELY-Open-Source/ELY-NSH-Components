//! 0293 PullToRefresh: the synced time shows; F5 asks for a sync and the syncing call shows while it runs.

use ely_nsh_base::pull_to_refresh;
use nsh_core::{MountItem, platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (said, busy) = (signal(String::new()), signal(false));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            pull_to_refresh()
                .label("feed")
                .items(vec!["CH 01".into(), "CH 02".into()])
                .labels(["PULL", "RELEASE", "SYNCING", "SYNCED AT {time}"].map(SharedString::from).to_vec())
                .loading(move || busy.get())
                .updated("09:41")
                .on_refresh(move || {
                    said.set("refresh".into());
                    busy.set(true);
                }),
        )
}

#[test]
fn f5_starts_a_sync() {
    let (mut app, seen) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("SYNCED AT 09:41"), "{:?}", app.screen().texts());
    assert!(app.shows("CH 02"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    let before = seen.lock().unwrap().len();
    app.press_key("f5").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:refresh"), "{:?}", app.screen().texts());
    // The native scroll view makes the room it shows in, which a headless run does not draw.
    let placed = crate::screen_texts(&app);
    assert!(placed.iter().any(|t| t == "SYNCING"), "{placed:?}");
    let seen = seen.lock().unwrap();
    let kept: Vec<_> = seen[before..].iter().filter_map(|i| match i {
        MountItem::Refreshing { id, refreshing: true } => Some(*id),
        _ => None,
    }).collect();
    assert_eq!(kept.len(), 1, "the scroll view is told to keep the room");
    assert!(seen.iter().any(|i| matches!(i, MountItem::ScrollBehavior { id, behavior } if *id == kept[0] && behavior.refresh_indicator == Some(ely_nsh_base::tokens::space::S9))), "the room is the indicator's height");
}
