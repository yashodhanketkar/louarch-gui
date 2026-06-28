//! Bluetooth options
//!
//! This module provides a view for bluetooth options.
use gtk::prelude::*;
use gtk4 as gtk;
use std::process;

use crate::view::_internal::add_margin;

/// Creates a view for bluetooth options
///
/// # Returns
/// * `gtk::Box` - The view
pub fn bluetooth_box() -> gtk::Box {
    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let bluetooth_label = gtk::Label::new(Some("Bluetooth Options"));
    let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);

    let connect_button = connect_button();
    let disconnect_button = disconnect_button();

    add_margin(&view_box);

    bluetooth_label.set_halign(gtk::Align::Center);
    action_row.set_halign(gtk::Align::Center);
    bluetooth_label.set_valign(gtk::Align::Center);
    action_row.set_valign(gtk::Align::Center);

    action_row.append(&connect_button);
    action_row.append(&disconnect_button);

    view_box.append(&bluetooth_label);
    view_box.append(&action_row);

    view_box
}

/// Creates a button for bluetooth connection
///
/// # Returns
/// * `gtk::Button` - The button
fn connect_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Connect");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["bluetooth", "connect"])
            .output();
    });

    btn
}

/// Creates a button for bluetooth disconnection
///
/// # Returns
/// * `gtk::Button` - The button
fn disconnect_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Disconnect");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["bluetooth", "disconnect"])
            .output();
    });

    btn
}
