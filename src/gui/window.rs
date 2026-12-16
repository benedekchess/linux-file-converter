use crate::cli::{ImageFormat, MarkdownOutputFormat, SupportedEncoding};
use crate::gui::converters::{ConversionTask, ConversionResult};
use crate::gui::widgets::{DropZone, FormatSelector, LogView, ProgressWidget};
use libadwaita::prelude::*;
use libadwaita::Application;
use gio::ListStore;
use glib::{clone, MainContext, Sender};
use gtk4::prelude::*;
use gtk4::{
    gio, glib, Box as GtkBox, Button, CheckButton, ComboBoxText, FileChooserDialog,
    FileChooserNative, FileFilter, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow,
    Separator, Switch, TextView, TextBuffer, ToggleButton,
};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Mutex;

const UI_STRING: &str = include_str!("../data/FCWindow.ui");

pub struct FCWindow {
    pub window: libadwaita::ApplicationWindow,
    pub notebook: libadwaita::TabView,
    pub image_drop_zone: GtkBox,
    pub image_output_format: ComboBoxText,
    pub image_quality: gtk4::Scale,
    pub markdown_drop_zone: GtkBox,
    pub markdown_output_format: ComboBoxText,
    pub markdown_gfm: CheckButton,
    pub markdown_toc: CheckButton,
    pub markdown_css: gtk4::Entry,
    pub encoding_drop_zone: GtkBox,
    pub encoding_from: ComboBoxText,
    pub encoding_to: ComboBoxText,
    pub progress_widget: ProgressWidget,
    pub log_view: LogView,
    pub convert_button: Button,
    pub clear_log_button: Button,
    pub files_to_convert: RefCell<Vec<PathBuf>>,
    pub current_task_type: RefCell<Option<String>>,
    pub sender: RefCell<Option<Sender<ConversionResult>>>,
}

impl FCWindow {
    pub fn new(app: &Application) -> Self {
        let builder = gtk4::Builder::from_string(UI_STRING);

        let window: libadwaita::ApplicationWindow = builder
            .object("FCWindow")
            .expect("Could not find FCWindow in UI");

        window.set_application(Some(app));

        let notebook: libadwaita::TabView = builder
            .object("notebook")
            .expect("Could not find notebook");

        let image_drop_zone: GtkBox = builder
            .object("image_drop_zone")
            .expect("Could not find image_drop_zone");

        let image_output_format: ComboBoxText = builder
            .object("image_output_format")
            .expect("Could not find image_output_format");

        let image_quality: gtk4::Scale = builder
            .object("image_quality")
            .expect("Could not find image_quality");

        let markdown_drop_zone: GtkBox = builder
            .object("markdown_drop_zone")
            .expect("Could not find markdown_drop_zone");

        let markdown_output_format: ComboBoxText = builder
            .object("markdown_output_format")
            .expect("Could not find markdown_output_format");

        let markdown_gfm: CheckButton = builder
            .object("markdown_gfm")
            .expect("Could not find markdown_gfm");

        let markdown_toc: CheckButton = builder
            .object("markdown_toc")
            .expect("Could not find markdown_toc");

        let markdown_css: gtk4::Entry = builder
            .object("markdown_css")
            .expect("Could not find markdown_css");

        let encoding_drop_zone: GtkBox = builder
            .object("encoding_drop_zone")
            .expect("Could not find encoding_drop_zone");

        let encoding_from: ComboBoxText = builder
            .object("encoding_from")
            .expect("Could not find encoding_from");

        let encoding_to: ComboBoxText = builder
            .object("encoding_to")
            .expect("Could not find encoding_to");

        let progress_widget_box: GtkBox = builder
            .object("progress_widget")
            .expect("Could not find progress_widget");

        let log_view_scrolled: ScrolledWindow = builder
            .object("log_view")
            .expect("Could not find log_view");

        let convert_button: Button = builder
            .object("convert_button")
            .expect("Could not find convert_button");

        let clear_log_button: Button = builder
            .object("clear_log_button")
            .expect("Could not find clear_log_button");

        let progress_widget = ProgressWidget::new();
        progress_widget_box.append(&progress_widget.widget);

        let log_view = LogView::new();
        log_view_scrolled.set_child(Some(&log_view.widget));

        let this = Self {
            window,
            notebook,
            image_drop_zone,
            image_output_format,
            image_quality,
            markdown_drop_zone,
            markdown_output_format,
            markdown_gfm,
            markdown_toc,
            markdown_css,
            encoding_drop_zone,
            encoding_from,
            encoding_to,
            progress_widget,
            log_view,
            convert_button,
            clear_log_button,
            files_to_convert: RefCell::new(Vec::new()),
            current_task_type: RefCell::new(None),
            sender: RefCell::new(None),
        };

        this.setup();
        this
    }

    pub fn present(&self) {
        self.window.present();
    }

    fn setup(&self) {
        self.setup_image_tab();
        self.setup_markdown_tab();
        self.setup_encoding_tab();
        self.setup_drop_zones();
        self.setup_signals();
    }

    fn setup_image_tab(&self) {
        let formats = [
            ("png", "PNG"),
            ("jpeg", "JPEG"),
            ("webp", "WEBP"),
            ("gif", "GIF"),
            ("bmp", "BMP"),
            ("tiff", "TIFF"),
            ("ico", "ICO"),
            ("tga", "TGA"),
            ("pnm", "PNM"),
            ("qoi", "QOI"),
        ];

        for (id, name) in formats {
            self.image_output_format.append(Some(id), name);
        }
        self.image_output_format.set_active(Some(1));

        self.image_quality.set_range(1.0, 100.0);
        self.image_quality.set_value(90.0);
        self.image_quality.set_draw_value(true);
        self.image_quality.set_value_pos(gtk4::PositionType::Right);
        self.image_quality.add_mark(90.0, gtk4::PositionType::Bottom, Some("Default"));
    }

    fn setup_markdown_tab(&self) {
        self.markdown_output_format.append(Some("html"), "HTML");
        self.markdown_output_format.append(Some("pdf"), "PDF");
        self.markdown_output_format.set_active(Some(0));

        self.markdown_gfm.set_active(true);
    }

    fn setup_encoding_tab(&self) {
        let encodings = SupportedEncoding::all();
        for enc in encodings {
            let name = enc.encoding_rs_name();
            let desc = enc.description();
            self.encoding_from.append(Some(name), &format!("{} ({})", name, desc));
            self.encoding_to.append(Some(name), &format!("{} ({})", name, desc));
        }
        self.encoding_from.set_active(Some(0));
        self.encoding_to.set_active(Some(1));
    }

    fn setup_drop_zones(&self) {
        let (sender, receiver) = MainContext::channel(glib::PRIORITY_DEFAULT);
        *self.sender.borrow_mut() = Some(sender.clone());

        let this = self.clone();
        receiver.attach(None, move |result| {
            this.handle_conversion_result(result);
            glib::ControlFlow::Continue
        });

        let image_sender = sender.clone();
        let image_drop = DropZone::new("Drop images here\nor click to browse", image_sender);
        self.image_drop_zone.append(&image_drop.widget);

        let markdown_sender = sender.clone();
        let markdown_drop = DropZone::new("Drop markdown files here\nor click to browse", markdown_sender);
        self.markdown_drop_zone.append(&markdown_drop.widget);

        let encoding_sender = sender.clone();
        let encoding_drop = DropZone::new("Drop text files here\nor click to browse", encoding_sender);
        self.encoding_drop_zone.append(&encoding_drop.widget);
    }

    fn setup_signals(&self) {
        self.convert_button.connect_clicked(clone!(@strong this => move |_| {
            this.on_convert_clicked();
        }));

        self.clear_log_button.connect_clicked(clone!(@strong this => move |_| {
            this.log_view.clear();
        }));

        self.notebook.connect_page_changed(clone!(@strong this => move |_, page| {
            if let Some(page) = page {
                let title = page.title().to_string();
                match title.as_str() {
                    "Images" => this.set_task_type("image"),
                    "Markdown" => this.set_task_type("markdown"),
                    "Encoding" => this.set_task_type("encoding"),
                    _ => {}
                }
            }
        }));
    }

    fn handle_conversion_result(&self, result: ConversionResult) {
        match result {
            ConversionResult::Progress(fraction) => {
                self.progress_widget.set_progress(fraction, "Converting...");
            }
            ConversionResult::Success(msg) => {
                self.progress_widget.complete("Complete");
                self.log_view.append(&format!("✓ {}", msg));
            }
            ConversionResult::Error(msg) => {
                self.progress_widget.complete("Error");
                self.log_view.append(&format!("✗ Error: {}", msg));
            }
        }
    }

    fn on_convert_clicked(&self) {
        let files = self.files_to_convert.borrow().clone();

        if files.is_empty() {
            self.log_view.append("✗ No files selected for conversion");
            return;
        }

        self.log_view.clear();
        self.progress_widget.show("Starting conversion...");

        let task_type = self.current_task_type.borrow().clone().unwrap_or_default();
        let tasks: Vec<ConversionTask> = files.into_iter().map(|input| {
            let output = self.generate_output_path(&input, &task_type);
            self.create_conversion_task(&input, &output, &task_type)
        }).collect();

        let sender = self.sender.borrow().clone().unwrap();
        std::thread::spawn(move || {
            crate::gui::converters::run_batch_conversions(tasks, sender);
        });
    }

    fn generate_output_path(&self, input: &PathBuf, task_type: &str) -> PathBuf {
        let ext = match task_type {
            "image" => {
                self.image_output_format.active_id()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "jpg".to_string())
            }
            "markdown" => {
                self.markdown_output_format.active_id()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "html".to_string())
            }
            "encoding" => input.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("txt")
                .to_string(),
            _ => "txt".to_string(),
        };

        input.with_extension(ext)
    }

    fn create_conversion_task(&self, input: &PathBuf, output: &PathBuf, task_type: &str) -> ConversionTask {
        match task_type {
            "image" => {
                let format = self.image_output_format.active_id()
                    .and_then(|s| ImageFormat::from_extension(&s));
                let quality = self.image_quality.value() as u8;
                ConversionTask::Image {
                    input: input.clone(),
                    output: output.clone(),
                    format,
                    quality,
                }
            }
            "markdown" => {
                let to = self.markdown_output_format.active_id()
                    .and_then(|s| match s.as_str() {
                        "html" => Some(MarkdownOutputFormat::Html),
                        "pdf" => Some(MarkdownOutputFormat::Pdf),
                        _ => None,
                    })
                    .unwrap_or(MarkdownOutputFormat::Html);
                let gfm = self.markdown_gfm.is_active();
                let toc = self.markdown_toc.is_active();
                let css = self.markdown_css.text().to_string();
                let css = if css.is_empty() { None } else { Some(css) };
                ConversionTask::Markdown {
                    input: input.clone(),
                    output: output.clone(),
                    to,
                    gfm,
                    toc,
                    css,
                }
            }
            "encoding" => {
                let from = self.encoding_from.active_id()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "utf-8".to_string());
                let to = self.encoding_to.active_id()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "utf-8".to_string());
                ConversionTask::Encoding {
                    input: input.clone(),
                    output: output.clone(),
                    from,
                    to,
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn add_files(&self, files: Vec<PathBuf>) {
        let mut current = self.files_to_convert.borrow_mut();
        current.extend(files.clone());
        self.log_view.append(&format!("Added {} file(s)", files.len()));
    }

    pub fn clear_files(&self) {
        self.files_to_convert.borrow_mut().clear();
        self.log_view.append("Cleared file list");
    }

    pub fn set_task_type(&self, task_type: &str) {
        *self.current_task_type.borrow_mut() = Some(task_type.to_string());
    }
}

impl Clone for FCWindow {
    fn clone(&self) -> Self {
        Self {
            window: self.window.clone(),
            notebook: self.notebook.clone(),
            image_drop_zone: self.image_drop_zone.clone(),
            image_output_format: self.image_output_format.clone(),
            image_quality: self.image_quality.clone(),
            markdown_drop_zone: self.markdown_drop_zone.clone(),
            markdown_output_format: self.markdown_output_format.clone(),
            markdown_gfm: self.markdown_gfm.clone(),
            markdown_toc: self.markdown_toc.clone(),
            markdown_css: self.markdown_css.clone(),
            encoding_drop_zone: self.encoding_drop_zone.clone(),
            encoding_from: self.encoding_from.clone(),
            encoding_to: self.encoding_to.clone(),
            progress_widget: ProgressWidget::new(),
            log_view: LogView::new(),
            convert_button: self.convert_button.clone(),
            clear_log_button: self.clear_log_button.clone(),
            files_to_convert: self.files_to_convert.clone(),
            current_task_type: self.current_task_type.clone(),
            sender: self.sender.clone(),
        }
    }
}