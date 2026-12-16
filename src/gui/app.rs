use libadwaita::prelude::*;
use libadwaita::Application;
use gtk4::gio;
use std::path::PathBuf;

mod imp {
    use super::*;
    use libadwaita::subclass::prelude::*;
    use glib::Properties;

    #[derive(Properties, Default)]
    #[properties(wrapper_type = super::FCApplication)]
    pub struct FCApplication {}

    #[glib::object_subclass]
    impl ObjectSubclass for FCApplication {
        const NAME: &'static str = "FCApplication";
        type Type = super::FCApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for FCApplication {}
    impl ApplicationImpl for FCApplication {
        fn activate(&self) {
            let app = self.obj();
            let window = crate::gui::window::FCWindow::new(app);
            window.setup();
            window.present();
        }

        fn open(&self, files: &[gio::File], _hint: &str) {
            let app = self.obj();
            let window = crate::gui::window::FCWindow::new(app);
            window.setup();

            let paths: Vec<PathBuf> = files.iter()
                .filter_map(|f| f.path())
                .collect();
            if !paths.is_empty() {
                window.add_files(paths);
            }
            window.present();
        }
    }

    impl adw::ApplicationImpl for FCApplication {}
    impl gio::ApplicationImpl for FCApplication {}
}

glib::wrapper! {
    pub struct FCApplication(ObjectSubclass<imp::FCApplication>)
        @extends adw::Application, gio::Application, gio::ActionGroup, gio::ActionMap,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl FCApplication {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("application-id", "org.linux_file_converter.FC")
            .property("flags", gio::ApplicationFlags::HANDLES_OPEN)
            .build()
    }
}

pub fn run() -> glib::ExitCode {
    let app = FCApplication::new();
    app.run()
}