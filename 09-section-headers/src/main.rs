use adw::prelude::*;
use gtk::glib;

mod columns;
mod headers;
mod library;
mod photo;
mod rows;
mod window;

const APP_ID: &str = "dev.fromthearchitect.gtkwidgets.SectionHeaders";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_activate(window::build);
    app.run()
}
