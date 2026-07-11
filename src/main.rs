mod services;
mod ui;

use adw::prelude::*;

const APP_ID: &str = "io.github.macoscontrolcenter.popos";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(ui::build_ui);
    app.run()
}
