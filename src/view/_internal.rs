//! Internal view functions
//!
//! These functions are used internally by the view module.
use gtk::prelude::*;
use gtk4 as gtk;

/// Adds margin to a box
///
/// Adds 10 pixels of margin to the left, right, top, and bottom of the
/// box.
///
/// # Arguments
/// * `b` - The box to add margin to
pub(crate) fn add_margin(b: &gtk::Box) {
    b.set_margin_start(10);
    b.set_margin_end(10);
    b.set_margin_top(10);
    b.set_margin_bottom(10);
}

/// Creates a separator
///
/// Creates a horizontal separator with a height of 1.
///
/// # Returns
/// * `gtk::Separator` - The separator
pub(crate) fn spacer() -> gtk::Separator {
    gtk::Separator::new(gtk::Orientation::Horizontal)
}
