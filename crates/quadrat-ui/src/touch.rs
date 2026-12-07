//! Pointer and keyboard touch notifications reported to the host.
//!
//! Components draw; they play nothing. A host that sounds provides [`Touches`] as context and
//! responds to each touch on its own. Without one, a touch is ignored.

use dioxus::prelude::*;

/// One user interaction touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    /// A line or band was pressed.
    Press,
    /// Focus moved to another line.
    Move,
}

/// Whom components notify of a touch. A host provides it as context.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touches(pub Callback<Touch>);

/// Returns a callback that forwards touches to the host's [`Touches`] context, if present.
#[must_use]
pub fn use_touches() -> Callback<Touch> {
    let told = try_use_context::<Touches>();
    use_callback(move |touch: Touch| {
        if let Some(Touches(tell)) = told {
            tell.call(touch);
        }
    })
}
