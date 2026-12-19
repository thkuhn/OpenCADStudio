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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_hooks_selection_is_unchanged() {
        let scene = 0u8;
        assert_eq!(expand_selection(&scene, &[1, 2, 3]), vec![1, 2, 3]);
    }
}
