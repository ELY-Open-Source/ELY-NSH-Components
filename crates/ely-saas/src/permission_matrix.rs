//! 1086 PermissionMatrix: which role may do what: permissions down the side, roles across the top, and a tick box where each meets, all changed in place. (compose ffc44666)

use ely_nsh_base::{PanelVariant, SilkscreenLabelVariant, Size, StackVariant, TextVariant, checkbox, panel, silkscreen_label, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PermissionMatrix`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PermissionMatrixProps {
    /// The roles, one column each.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The permissions, one row each.
    #[prop(default)]
    pub permissions: Prop<Vec<SharedString>>,
    /// The roles each permission is granted to.
    #[prop(default)]
    pub grants: Prop<Vec<Vec<u32>>>,
    /// Plain rows or ruled rows.
    #[prop(default)]
    pub variant: Prop<PermissionMatrixVariant>,
}

/// The looks of [`PermissionMatrix`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PermissionMatrixVariant {
    /// Plain rows.
    #[default]
    Plain,
    /// Ruled rows.
    Ruled,
}

/// What a [`PermissionMatrix`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PermissionMatrixEvent {
    /// A box was ticked or cleared.
    #[args(permission, role, granted)]
    Toggle(u32, u32, bool),
}

/// which role may do what: permissions down the side, roles across the top, and a tick box where each meets, all changed in place.
#[component]
pub fn PermissionMatrix(props: PermissionMatrixProps, cx: Scope<PermissionMatrixEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let changed = signal(Vec::<(u32, u32, bool)>::new());
            let has = move |p: u32, r: u32| changed.get().iter().rev().find(|(a, b, _)| *a == p && *b == r).map(|(_, _, on)| *on).unwrap_or_else(|| props.grants.with(|g| g.get(p as usize).is_some_and(|x| x.contains(&r))));
            let grid = dynamic(move || stack().variant(StackVariant::Column)
                .child(stack().variant(StackVariant::Row).child(silkscreen_label().text(copy::PM_CORNER()).variant(SilkscreenLabelVariant::Rule)).children(props.roles.get().into_iter().map(|r| silkscreen_label().text(r).variant(SilkscreenLabelVariant::Boxed))))
                .children(props.permissions.get().into_iter().enumerate().map(|(p, name)| stack().variant(StackVariant::Row)
                    .child(text().text(name.clone()).variant(match props.variant.get() { PermissionMatrixVariant::Plain => TextVariant::Body, PermissionMatrixVariant::Ruled => TextVariant::Card }))
                    .children(props.roles.get().into_iter().enumerate().map(move |(r, role)| checkbox().label(SharedString::from(copy::PM_CELL().replace("{permission}", &name).replace("{role}", &role))).checked(has(p as u32, r as u32)).size(Size::Small)
                        .on_change(move |v: &bool| { changed.update(|c| c.push((p as u32, r as u32, *v))); cx.emit(PermissionMatrixEvent::Toggle(p as u32, r as u32, *v)) })))))
                .into_element());
            panel().title(copy::PM_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    grid
                )
        })
    })
}
