use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, glib};
use gtk4 as gtk;

mod view;

fn main() -> glib::ExitCode {
    let application = Application::builder()
        .application_id("org.louarch.gui")
        .build();

    application.connect_activate(run_app);
    application.run()
}

pub fn run_app(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Dyanmic content page")
        .default_width(350)
        .default_height(70)
        .build();

    window.set_child(Some(&view::main_view(app, &window)));
    window.present();
}
