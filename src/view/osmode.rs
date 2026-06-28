//! OS mode options
//!
//! This module provides a view for os mode options.
use gtk::prelude::*;
use gtk4 as gtk;
use std::process;

use crate::view::_internal::add_margin;

/// Creates a view for os mode options
///
/// # Returns
/// * `gtk::Box` - The view
pub fn osmode_box() -> gtk::Box {
    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let osmode_label = gtk::Label::new(Some("System mode options"));
    let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let game_button = game_button();
    let night_button = night_button();

    add_margin(&view_box);

    osmode_label.set_halign(gtk::Align::Center);
    osmode_label.set_valign(gtk::Align::Center);
    action_row.set_halign(gtk::Align::Center);
    action_row.set_valign(gtk::Align::Center);

    action_row.append(&game_button);
    action_row.append(&night_button);

    view_box.append(&osmode_label);
    view_box.append(&action_row);

    view_box
}

/// Creates a button for game mode
///
/// # Returns
/// * `gtk::Button` - The button
fn game_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Game");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["osmode", "game"])
            .output();
    });

    btn
}

/// Creates a button for night mode
///
/// # Returns
/// * `gtk::Button` - The button
fn night_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Night");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["osmode", "night"])
            .output();
    });

    btn
}
