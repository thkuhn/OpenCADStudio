//! Extension points that let a module add behaviour to core code without the
//! core knowing the module. Hooks register themselves with `inventory::submit!`;
//! core code only calls the functions in this file. With no hook registered
//! every function is a no-op.
//!
//! Hooks use plain types only (`u64` handles, `&dyn Any` for the core's own
//! types), so they can be called from any crate.

use std::any::Any;

/// Grows a selection: given the handles picked by the user, returns the
/// handles that belong with them (e.g. all parts of a composite object).
/// `scene` is the core's scene object; implementors downcast it.
pub struct SelectionExpandHook {
    pub expand: fn(scene: &dyn Any, handles: &[u64]) -> Vec<u64>,
}

inventory::collect!(SelectionExpandHook);

/// Runs every registered [`SelectionExpandHook`] in turn. Returns the input
/// unchanged when none is registered.
pub fn expand_selection(scene: &dyn Any, handles: &[u64]) -> Vec<u64> {
    let mut current = handles.to_vec();
    for hook in inventory::iter::<SelectionExpandHook> {
        current = (hook.expand)(scene, &current);
    }
    current
}

/// How one row of a status-bar pill menu is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusRowKind {
    /// Bold section title, not clickable.
    Heading,
    /// Plain text, not clickable.
    Info,
    /// Clickable row with a check mark.
    Choice { checked: bool },
    /// Clickable, emphasised row.
    Primary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRow {
    pub kind: StatusRowKind,
    pub label: String,
    /// Id passed to [`resolve_status_action`] when the row is clicked.
    pub action: Option<String>,
}

/// One pill a module adds to the status bar.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusPill {
    pub label: String,
    pub tooltip: String,
    pub menu_width: f32,
    pub rows: Vec<StatusRow>,
    /// Action id run on a right click, if any.
    pub right_click: Option<String>,
}

/// Adds pills to the status bar. `host` is the core's application object and
/// `tab` the active tab index; implementors downcast `host`.
pub struct StatusPillsHook {
    pub pills: fn(host: &dyn Any, tab: usize) -> Vec<StatusPill>,
}

inventory::collect!(StatusPillsHook);

/// Turns a status action id into the core's message. The box holds the
/// core's own message type; `None` means the id is not this hook's.
pub struct StatusActionHook {
    pub resolve: fn(id: &str) -> Option<Box<dyn Any>>,
}

inventory::collect!(StatusActionHook);

/// Pills of every registered [`StatusPillsHook`], in registration order.
pub fn status_pills(host: &dyn Any, tab: usize) -> Vec<StatusPill> {
    inventory::iter::<StatusPillsHook>
        .into_iter()
        .flat_map(|hook| (hook.pills)(host, tab))
        .collect()
}

/// The first registered hook's answer for `id`.
pub fn resolve_status_action(id: &str) -> Option<Box<dyn Any>> {
    inventory::iter::<StatusActionHook>
        .into_iter()
        .find_map(|hook| (hook.resolve)(id))
}

/// What a hook menu row does when picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuHookAction {
    /// Id passed to [`resolve_menu_action`].
    Hook(String),
    /// Name of a registered command to start.
    Command(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuHookItem {
    pub label: String,
    pub action: MenuHookAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuHookRow {
    Item(MenuHookItem),
    Separator,
    /// Accordion submenu; `id` is any stable string, see [`submenu_key`].
    Submenu {
        id: String,
        label: String,
        items: Vec<MenuHookItem>,
    },
}

/// Rows a module adds to the viewport context menu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuHookRows {
    /// Replaces the whole menu when set.
    pub exclusive: Option<Vec<MenuHookRow>>,
    /// Inserted before the "Isolate" submenu of the idle menu.
    pub before_isolate: Vec<MenuHookRow>,
    /// Appended to the end of the idle menu.
    pub trailing: Vec<MenuHookRow>,
}

/// Stable numeric key of a submenu id (FNV-1a).
pub fn submenu_key(id: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in id.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Turns a menu action id into the core's message (boxed); `None` = not
/// this hook's id.
pub struct MenuActionHook {
    pub resolve: fn(id: &str) -> Option<Box<dyn Any>>,
}

inventory::collect!(MenuActionHook);

pub fn resolve_menu_action(id: &str) -> Option<Box<dyn Any>> {
    inventory::iter::<MenuActionHook>
        .into_iter()
        .find_map(|hook| (hook.resolve)(id))
}

/// Builds the core's message that opens a module's style picker.
/// `field` names the properties row (empty = the active command); `handles`
/// are the target entities. The box holds the core's message type.
pub struct PickerOpenHook {
    pub open: fn(field: &str, handles: &[u64]) -> Option<Box<dyn Any>>,
}

inventory::collect!(PickerOpenHook);

pub fn picker_open_message(field: &str, handles: &[u64]) -> Option<Box<dyn Any>> {
    inventory::iter::<PickerOpenHook>
        .into_iter()
        .find_map(|hook| (hook.open)(field, handles))
}

/// Marks entities a module derives from other data (display-only solids).
/// `entity` is the core's entity type; implementors downcast it.
pub struct DerivedDisplayHook {
    pub is_derived: fn(entity: &dyn Any) -> bool,
}

inventory::collect!(DerivedDisplayHook);

/// True when any registered hook calls `entity` a derived display object.
pub fn is_derived_display(entity: &dyn Any) -> bool {
    inventory::iter::<DerivedDisplayHook>
        .into_iter()
        .any(|hook| (hook.is_derived)(entity))
}

/// Lets an entity on a switched-off layer stay visible, e.g. while it is
/// selected or hovered. `highlighted` is true then.
pub struct LayerOffRevealHook {
    pub reveal: fn(layer: &str, highlighted: bool) -> bool,
}

inventory::collect!(LayerOffRevealHook);

pub fn reveal_on_off_layer(layer: &str, highlighted: bool) -> bool {
    inventory::iter::<LayerOffRevealHook>
        .into_iter()
        .any(|hook| (hook.reveal)(layer, highlighted))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_hooks_are_inert_without_registration() {
        assert!(!is_derived_display(&0u8));
        assert!(!reveal_on_off_layer("L", true));
    }

    #[test]
    fn picker_hook_is_inert_without_registration() {
        assert!(picker_open_message("x", &[1]).is_none());
    }

    #[test]
    fn menu_hooks_are_inert_without_registration() {
        assert!(resolve_menu_action("x").is_none());
        assert_eq!(MenuHookRows::default().exclusive, None);
        assert_ne!(submenu_key("a"), submenu_key("b"));
    }

    #[test]
    fn without_hooks_status_bar_is_unchanged() {
        let host = 0u8;
        assert!(status_pills(&host, 0).is_empty());
        assert!(resolve_status_action("x").is_none());
    }

    #[test]
    fn without_hooks_selection_is_unchanged() {
        let scene = 0u8;
        assert_eq!(expand_selection(&scene, &[1, 2, 3]), vec![1, 2, 3]);
    }
}
