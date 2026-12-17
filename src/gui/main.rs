use adw::prelude::*;
use adw::Application;
use gio;
use glib;
use gtk4::prelude::*;
use std::path::PathBuf;
use std::process::Command;

const APP_ID: &str = "org.linux_file_converter.FC";

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    app.connect_activate(build_ui);
    app.connect_open(|app, files, _hint| {
        let paths: Vec<PathBuf> = files.iter().filter_map(|f| f.path()).collect();
        if !paths.is_empty() {
            show_conversion_dialog(app, paths);
        }
    });

    app.run()
}

fn build_ui(app: &Application) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Linux File Converter")
        .default_width(600)
        .default_height(400)
        .build();

    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);

    // Header
    let header = gtk4::Label::new(Some("Linux File Converter"));
    header.add_css_class("title-1");
    header.set_halign(gtk4::Align::Center);
    content.append(&header);

    let subtitle = gtk4::Label::new(Some("Choose a conversion type and select files"));
    subtitle.add_css_class("dim-label");
    subtitle.set_halign(gtk4::Align::Center);
    content.append(&subtitle);

    content.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));

    // Image conversion button
    let image_btn = create_action_button(
        "image-x-generic-symbolic",
        "Image Conversion",
        "Convert PNG, JPEG, WEBP, GIF, BMP, TIFF, etc.",
        |app| show_file_chooser(app, "image", &["*.png", "*.jpg", "*.jpeg", "*.webp", "*.gif", "*.bmp", "*.tiff", "*.tif", "*.ico", "*.tga", "*.pnm", "*.qoi"]),
    );
    content.append(&image_btn);

    // Markdown conversion button
    let md_btn = create_action_button(
        "text-x-markdown-symbolic",
        "Markdown to HTML/PDF",
        "Convert Markdown files to HTML or PDF",
        |app| show_file_chooser(app, "markdown", &["*.md", "*.markdown", "*.mkd"]),
    );
    content.append(&md_btn);

    // Encoding conversion button
    let enc_btn = create_action_button(
        "text-x-generic-symbolic",
        "Text Encoding Conversion",
        "Convert between UTF-8, ASCII, Latin-1, UTF-16, etc.",
        |app| show_file_chooser(app, "encoding", &["*.txt", "*.text", "*.log", "*.csv", "*.xml", "*.html", "*.md"]),
    );
    content.append(&enc_btn);

    content.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));

    // Settings button
    let settings_btn = gtk4::Button::builder()
        .icon_name("preferences-system-symbolic")
        .label("Settings")
        .css_classes(["flat"])
        .build();
    settings_btn.connect_clicked(|_| {
        // TODO: Show settings dialog
    });
    content.append(&settings_btn);

    window.set_content(Some(&content));
    window.present();
}

fn create_action_button<F>(icon: &str, title: &str, description: &str, callback: F) -> gtk4::Widget
where
    F: Fn(&adw::Application) + 'static,
{
    let button = gtk4::Button::new();
    button.add_css_class("flat");
    button.set_hexpand(true);
    button.set_valign(gtk4::Align::Center);

    let box_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 16);
    box_content.set_margin_top(12);
    box_content.set_margin_bottom(12);
    box_content.set_margin_start(16);
    box_content.set_margin_end(16);

    let icon_widget = gtk4::Image::from_icon_name(icon);
    icon_widget.set_pixel_size(32);
    box_content.append(&icon_widget);

    let text_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    text_box.set_hexpand(true);

    let title_label = gtk4::Label::new(Some(title));
    title_label.add_css_class("title-3");
    title_label.set_halign(gtk4::Align::Start);
    text_box.append(&title_label);

    let desc_label = gtk4::Label::new(Some(description));
    desc_label.add_css_class("dim-label");
    desc_label.set_halign(gtk4::Align::Start);
    text_box.append(&desc_label);

    box_content.append(&text_box);
    button.set_child(Some(&box_content));

    button.connect_clicked(move |btn| {
        if let Some(window) = btn.root().and_then(|r| r.downcast::<adw::ApplicationWindow>().ok()) {
            if let Some(app) = window.application() {
                if let Some(app) = app.downcast_ref::<adw::Application>() {
                    callback(app);
                }
            }
        }
    });

    button.upcast()
}

fn show_file_chooser(app: &adw::Application, conv_type: &str, patterns: &[&str]) {
    let dialog = gtk4::FileDialog::new();
    dialog.set_title(&format!("Select files for {} conversion", conv_type));
    
    let filter = gtk4::FileFilter::new();
    filter.set_name(Some("Supported files"));
    for pattern in patterns {
        filter.add_pattern(pattern);
    }
    
    let all_filter = gtk4::FileFilter::new();
    all_filter.set_name(Some("All files"));
    all_filter.add_pattern("*");
    
    let store = gio::ListStore::new::<gtk4::FileFilter>();
    store.append(&filter);
    store.append(&all_filter);
    dialog.set_filters(Some(&store));
    
    let app_clone = app.clone();
    dialog.open_multiple(
        Some(&app.active_window().unwrap()),
        None::<&gio::Cancellable>,
        move |result| {
            match result {
                Ok(files_model) => {
                    let mut paths = Vec::new();
                    for i in 0..files_model.n_items() {
                        if let Some(obj) = files_model.item(i) {
                            if let Some(file) = obj.downcast_ref::<gio::File>() {
                                if let Some(path) = file.path() {
                                    paths.push(path);
                                }
                            }
                        }
                    }
                    if !paths.is_empty() {
                        show_conversion_dialog(&app_clone, paths);
                    }
                }
                Err(e) => {
                    eprintln!("File selection error: {}", e);
                }
            }
        },
    );
}

fn show_conversion_dialog(app: &adw::Application, files: Vec<PathBuf>) {
    let files_display = files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n");
    let dialog = adw::MessageDialog::builder()
        .heading(&format!("Convert {} file(s)?", files.len()))
        .body(&format!("Files:\n{}", files_display))
        .build();

    dialog.add_response("cancel", "Cancel");
    dialog.add_response("convert", "Convert");
    dialog.set_response_appearance("convert", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("convert"));
    dialog.set_close_response("cancel");

    let files_clone = files.clone();
    dialog.connect_response(None, move |dialog: &adw::MessageDialog, response: &str| {
        if response == "convert" {
            run_conversion(files_clone.clone());
        }
        dialog.destroy();
    });

    if let Some(window) = app.active_window() {
        dialog.set_transient_for(Some(&window));
    }
    dialog.present();
}

fn run_conversion(files: Vec<PathBuf>) {
    std::thread::spawn(move || {
        for file in &files {
            let output = determine_output_path(file);
            let args = build_conversion_args(file, &output);
            
            let status = Command::new("fc")
                .args(&args)
                .status();
            
            match status {
                Ok(s) if s.success() => {
                    println!("✓ Converted {}", file.display());
                }
                Ok(s) => {
                    eprintln!("✗ Failed to convert {}: exit code {}", file.display(), s);
                }
                Err(e) => {
                    eprintln!("✗ Error running fc for {}: {}", file.display(), e);
                }
            }
        }
        
        show_notification("Conversion complete", &format!("Processed {} files", files.len()));
    });
}

fn determine_output_path(input: &PathBuf) -> PathBuf {
    let ext = input.extension().and_then(|e| e.to_str()).unwrap_or("");
    let new_ext = match ext.to_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif" | "ico" | "tga" | "pnm" | "qoi" => "jpg",
        "md" | "markdown" | "mkd" => "html",
        _ => "txt",
    };
    input.with_extension(new_ext)
}

fn build_conversion_args(input: &PathBuf, output: &PathBuf) -> Vec<String> {
    let ext = input.extension().and_then(|e| e.to_str()).unwrap_or("");
    let mut args = vec![];
    
    match ext.to_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif" | "ico" | "tga" | "pnm" | "qoi" => {
            args.push("image".to_string());
            args.push(input.to_string_lossy().to_string());
            args.push(output.to_string_lossy().to_string());
        }
        "md" | "markdown" | "mkd" => {
            args.push("markdown".to_string());
            args.push(input.to_string_lossy().to_string());
            args.push(output.to_string_lossy().to_string());
        }
        _ => {
            args.push("encoding".to_string());
            args.push(input.to_string_lossy().to_string());
            args.push(output.to_string_lossy().to_string());
            args.push("--from".to_string());
            args.push("utf-8".to_string());
            args.push("--to".to_string());
            args.push("latin1".to_string());
        }
    }
    
    args
}

fn show_notification(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .arg(title)
        .arg(body)
        .arg("--icon=linux-file-converter")
        .status();
}