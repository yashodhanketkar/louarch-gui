//! Audio options
//!
//! This module provides a view for audio options.
use std::process;

use gtk::prelude::*;
use gtk4 as gtk;

use crate::view::_internal::add_margin;

/// Creates a view for audio options
///
/// # Returns
/// * `gtk::Box` - The view
pub fn audio_box() -> gtk::Box {
    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let audio_label = gtk::Label::new(Some("Audio In/Out Options"));
    let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);

    let sink_button = sink_button();
    let source_button = source_button();

    add_margin(&view_box);

    audio_label.set_halign(gtk::Align::Center);
    action_row.set_halign(gtk::Align::Center);
    audio_label.set_valign(gtk::Align::Center);
    action_row.set_valign(gtk::Align::Center);

    action_row.append(&sink_button);
    action_row.append(&source_button);

    view_box.append(&audio_label);
    view_box.append(&action_row);

    view_box
}

/// Creates a button for audio output
///
/// # Returns
/// * `gtk::Button` - The button
fn sink_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Output");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["audio", "sink"])
            .output();
    });

    btn
}

/// Creates a button for audio input
///
/// # Returns
/// * `gtk::Button` - The button
fn source_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Input");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["audio", "source"])
            .output();
    });

    btn
}
