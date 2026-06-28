//! Wallpaper options
//!
//! This module provides a view for wallpaper options.
use gtk::prelude::*;
use gtk4 as gtk;
use std::process;

use crate::view::_internal::add_margin;

/// Creates a view for wallpaper options
///
/// # Returns
/// * `gtk::Box` - The view
pub fn wallpaper_box() -> gtk::Box {
    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let wallpaper_label = gtk::Label::new(Some("Wallpaper Options"));
    let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);

    let select_button = select_button();
    let random_button = random_button();
    add_margin(&view_box);

    wallpaper_label.set_halign(gtk::Align::Center);
    action_row.set_halign(gtk::Align::Center);
    wallpaper_label.set_valign(gtk::Align::Center);
    action_row.set_valign(gtk::Align::Center);

    action_row.append(&select_button);
    action_row.append(&random_button);

    view_box.append(&wallpaper_label);
    view_box.append(&action_row);

    view_box
}

/// Creates a button for wallpaper selection
///
/// # Returns
/// * `gtk::Button` - The button
fn select_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Select");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["wallpaper", "select"])
            .output();
    });

    btn
}

/// Creates a button for wallpaper randomization
///
/// # Returns
/// * `gtk::Button` - The button
fn random_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Random");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["wallpaper", "random"])
            .output();
    });

    btn
}
