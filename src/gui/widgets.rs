use gtk4::prelude::*;
use gtk4::{glib, DropTarget, gdk};
use std::path::PathBuf;

pub struct DropZone {
    pub widget: gtk4::Box,
    pub file_dropped: glib::Sender<Vec<PathBuf>>,
}

impl DropZone {
    pub fn new(label: &str, sender: glib::Sender<Vec<PathBuf>>) -> Self {
        let box_widget = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
        box_widget.set_css_classes(&["drop-zone"]);
        box_widget.set_hexpand(true);
        box_widget.set_vexpand(true);
        box_widget.set_valign(gtk4::Align::Center);
        box_widget.set_halign(gtk4::Align::Center);

        let icon = gtk4::Image::from_icon_name("document-open-symbolic");
        icon.set_pixel_size(48);
        icon.set_css_classes(&["dim-label"]);

        let label_widget = gtk4::Label::new(Some(label));
        label_widget.set_css_classes(&["title-3"]);

        let sub_label = gtk4::Label::new(Some("Drag and drop files here, or click to browse"));
        sub_label.set_css_classes(&["dim-label"]);

        box_widget.append(&icon);
        box_widget.append(&label_widget);
        box_widget.append(&sub_label);

        let drop_target = DropTarget::new::<gdk::FileList, Vec<PathBuf>>();
        drop_target.connect_drop(move |_, files| {
            let paths: Vec<PathBuf> = files
                .iter()
                .filter_map(|f| f.path())
                .collect();
            if !paths.is_empty() {
                sender.send(paths).ok();
            }
            glib::Propagation::Stop
        });
        box_widget.add_controller(drop_target);

        let gesture = gtk4::GestureClick::new();
        gesture.connect_released(move |_, _, _, _| {
            // TODO: Open file chooser dialog
        });
        box_widget.add_controller(gesture);

        Self {
            widget: box_widget,
            file_dropped: sender,
        }
    }
}

pub struct FormatSelector {
    pub widget: gtk4::Box,
    pub combo: gtk4::ComboBoxText,
}

impl FormatSelector {
    pub fn new(label_text: &str, formats: &[(&str, &str)], default: Option<usize>) -> Self {
        let box_widget = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        box_widget.set_hexpand(true);

        let label = gtk4::Label::new(Some(label_text));
        label.set_halign(gtk4::Align::Start);
        label.set_valign(gtk4::Align::Center);
        label.set_size_request(100, -1);

        let combo = gtk4::ComboBoxText::new();
        combo.set_hexpand(true);
        for (id, name) in formats {
            combo.append(Some(id), name);
        }
        if let Some(idx) = default {
            combo.set_active(Some(idx as u32));
        } else {
            combo.set_active(Some(0));
        }

        box_widget.append(&label);
        box_widget.append(&combo);

        Self { widget: box_widget, combo }
    }

    pub fn active_format(&self) -> Option<String> {
        self.combo.active_id().map(|s| s.to_string())
    }

    pub fn set_active(&self, index: usize) {
        self.combo.set_active(Some(index as u32));
    }
}

pub struct ProgressWidget {
    pub widget: gtk4::Box,
    pub progress_bar: gtk4::ProgressBar,
    pub label: gtk4::Label,
    pub spinner: gtk4::Spinner,
}

impl ProgressWidget {
    pub fn new() -> Self {
        let box_widget = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        box_widget.set_visible(false);

        let progress_bar = gtk4::ProgressBar::new();
        progress_bar.set_show_text(true);
        progress_bar.set_hexpand(true);

        let label = gtk4::Label::new(None::<&str>);
        label.set_halign(gtk4::Align::Start);
        label.set_css_classes(&["dim-label"]);

        let spinner = gtk4::Spinner::new();
        spinner.set_size_request(24, 24);

        let hbox = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        hbox.append(&spinner);
        hbox.append(&label);

        box_widget.append(&hbox);
        box_widget.append(&progress_bar);

        Self {
            widget: box_widget,
            progress_bar,
            label,
            spinner,
        }
    }

    pub fn show(&self, message: &str) {
        self.widget.set_visible(true);
        self.label.set_text(message);
        self.spinner.start();
        self.progress_bar.set_fraction(0.0);
    }

    pub fn hide(&self) {
        self.widget.set_visible(false);
        self.spinner.stop();
    }

    pub fn set_progress(&self, fraction: f64, message: &str) {
        self.progress_bar.set_fraction(fraction.clamp(0.0, 1.0));
        self.label.set_text(message);
    }

    pub fn complete(&self, message: &str) {
        self.progress_bar.set_fraction(1.0);
        self.label.set_text(message);
        self.spinner.stop();
    }
}

pub struct LogView {
    pub widget: gtk4::ScrolledWindow,
    pub text_view: gtk4::TextView,
    pub buffer: gtk4::TextBuffer,
}

impl LogView {
    pub fn new() -> Self {
        let buffer = gtk4::TextBuffer::new(None);
        let text_view = gtk4::TextView::new_with_buffer(&buffer);
        text_view.set_editable(false);
        text_view.set_cursor_visible(false);
        text_view.set_wrap_mode(gtk4::WrapMode::WordChar);
        text_view.set_monospace(true);
        text_view.set_top_margin(8);
        text_view.set_bottom_margin(8);
        text_view.set_left_margin(8);
        text_view.set_right_margin(8);
        text_view.set_css_classes(&["log-view"]);

        let scrolled = gtk4::ScrolledWindow::new();
        scrolled.set_child(Some(&text_view));
        scrolled.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        scrolled.set_hexpand(true);
        scrolled.set_vexpand(true);
        scrolled.set_min_content_height(150);

        Self {
            widget: scrolled,
            text_view,
            buffer,
        }
    }

    pub fn append(&self, text: &str) {
        let end_iter = self.buffer.end_iter();
        self.buffer.insert(&end_iter, text);
        self.buffer.insert(&end_iter, "\n");

        let mark = self.buffer.create_mark(None, &self.buffer.end_iter(), false);
        self.text_view.scroll_mark_onscreen(&mark);
    }

    pub fn clear(&self) {
        self.buffer.set_text("");
    }
}