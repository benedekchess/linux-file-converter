use adw::prelude::*;
use adw::Application;
use gio;
use glib;
use gtk4::prelude::*;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

const APP_ID: &str = "org.linux_file_converter.FC";

#[derive(Clone, Debug)]
struct Settings {
    default_output_dir: PathBuf,
    image_output_format: String,
    markdown_output_format: String,
    encoding_from: String,
    encoding_to: String,
}

impl Default for Settings {
    fn default() -> Self {
        let downloads = dirs::download_dir().unwrap_or_else(|| PathBuf::from("."));
        Self {
            default_output_dir: downloads,
            image_output_format: "jpg".to_string(),
            markdown_output_format: "html".to_string(),
            encoding_from: "utf-8".to_string(),
            encoding_to: "latin1".to_string(),
        }
    }
}

fn main() -> glib::ExitCode {
    let settings = Arc::new(Mutex::new(Settings::default()));
    
    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    let settings_clone = settings.clone();
    app.connect_activate(move |app| build_ui(app, settings_clone.clone()));
    
    let settings_clone = settings.clone();
    app.connect_open(move |app, files, _hint| {
        let paths: Vec<PathBuf> = files.iter().filter_map(|f| f.path()).collect();
        if !paths.is_empty() {
            show_conversion_dialog(app, paths, "image".to_string(), settings_clone.clone());
        }
    });

    app.run()
}

fn build_ui(app: &Application, settings: Arc<Mutex<Settings>>) {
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
        {
            let settings = settings.clone();
            move |app| show_file_chooser(app, "image".to_string(), settings.clone())
        },
    );
    content.append(&image_btn);

    // Markdown conversion button
    let md_btn = create_action_button(
        "text-x-markdown-symbolic",
        "Markdown to HTML/PDF",
        "Convert Markdown files to HTML or PDF",
        {
            let settings = settings.clone();
            move |app| show_file_chooser(app, "markdown".to_string(), settings.clone())
        },
    );
    content.append(&md_btn);

    // Encoding conversion button
    let enc_btn = create_action_button(
        "text-x-generic-symbolic",
        "Text Encoding Conversion",
        "Convert between UTF-8, ASCII, Latin-1, UTF-16, etc.",
        {
            let settings = settings.clone();
            move |app| show_file_chooser(app, "encoding".to_string(), settings.clone())
        },
    );
    content.append(&enc_btn);

    content.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));

    // Settings button
    let settings_btn = gtk4::Button::builder()
        .icon_name("preferences-system-symbolic")
        .label("Settings")
        .css_classes(["flat"])
        .build();
    let settings_dialog_settings = settings.clone();
    let app_for_settings = app.clone();
    settings_btn.connect_clicked(move |_| {
        show_settings_dialog(&app_for_settings, settings_dialog_settings.clone());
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

fn show_file_chooser(app: &adw::Application, conv_type: String, settings: Arc<Mutex<Settings>>) {
    let dialog = gtk4::FileDialog::new();
    dialog.set_title(&format!("Select files for {} conversion", conv_type));
    
    let (filter_patterns, settings_lock) = {
        let s = settings.lock().unwrap();
        let patterns = match conv_type.as_str() {
            "image" => vec!["*.png", "*.jpg", "*.jpeg", "*.webp", "*.gif", "*.bmp", "*.tiff", "*.tif", "*.ico", "*.tga", "*.pnm", "*.qoi"],
            "markdown" => vec!["*.md", "*.markdown", "*.mkd"],
            "encoding" => vec!["*.txt", "*.text", "*.log", "*.csv", "*.xml", "*.html", "*.md"],
            _ => vec!["*"],
        };
        (patterns, settings.clone())
    };
    
    let filter = gtk4::FileFilter::new();
    filter.set_name(Some("Supported files"));
    for pattern in filter_patterns {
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
    let conv_type_clone = conv_type.clone();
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
                        show_conversion_dialog(&app_clone, paths, conv_type_clone.clone(), settings_lock.clone());
                    }
                }
                Err(e) => {
                    eprintln!("File selection error: {}", e);
                }
            }
        },
    );
}

fn show_conversion_dialog(app: &adw::Application, files: Vec<PathBuf>, conv_type: String, settings: Arc<Mutex<Settings>>) {
    let files_display = files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n");
    
    let (output_formats, current_format) = {
        let s = settings.lock().unwrap();
        match conv_type.as_str() {
            "image" => (vec!["jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff"], s.image_output_format.clone()),
            "markdown" => (vec!["html", "pdf"], s.markdown_output_format.clone()),
            "encoding" => (vec!["txt"], "txt".to_string()),
            _ => (vec!["txt"], "txt".to_string()),
        }
    };
    
    // Create a custom dialog with format selection
    let dialog = adw::MessageDialog::new(
        Some(&app.active_window().unwrap()),
        Some(&format!("Convert {} file(s)?", files.len())),
        Some(&format!("Files:\n{}", files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n")))
    );
    
    dialog.add_response("cancel", "Cancel");
    dialog.add_response("convert", "Convert");
    dialog.set_response_appearance("convert", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("convert"));
    dialog.set_close_response("cancel");
    
    // Add format selection if multiple formats available
    if output_formats.len() > 1 {
        let format_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        format_box.set_margin_top(12);
        format_box.set_margin_bottom(12);
        format_box.set_margin_start(12);
        format_box.set_margin_end(12);
        
        let format_label = gtk4::Label::new(Some("Output format:"));
        format_label.set_valign(gtk4::Align::Center);
        
        let dropdown = gtk4::DropDown::from_strings(&output_formats);
        if let Some(index) = output_formats.iter().position(|&f| f == current_format) {
            dropdown.set_selected(index as u32);
        }
        
        format_box.append(&format_label);
        format_box.append(&dropdown);
        
        dialog.set_extra_child(Some(&format_box));
    }
    
    let files_clone = files.clone();
    let conv_type_clone = conv_type.clone();
    let settings_clone = settings.clone();
    let output_formats_clone = output_formats.clone();
    
    dialog.connect_response(None, move |dialog: &adw::MessageDialog, response: &str| {
        if response == "convert" {
            let format = if let Some(extra) = dialog.extra_child() {
                if let Some(box_widget) = extra.downcast_ref::<gtk4::Box>() {
                    if let Some(dropdown) = box_widget.last_child() {
                        if let Some(dropdown) = dropdown.downcast_ref::<gtk4::DropDown>() {
                            if let Some(item) = dropdown.selected_item() {
                                if let Some(string_obj) = item.downcast_ref::<gtk4::StringObject>() {
                                    string_obj.string().to_string()
                                } else {
                                    current_format.clone()
                                }
                            } else { current_format.clone() }
                        } else { current_format.clone() }
                    } else { current_format.clone() }
                } else { current_format.clone() }
            } else { current_format.clone() };
            
            run_conversion_with_format(files_clone.clone(), conv_type_clone.clone(), format, settings_clone.clone());
        }
        dialog.destroy();
    });
    
    dialog.present();
}

fn show_settings_dialog(app: &adw::Application, settings: Arc<Mutex<Settings>>) {
    let dialog = adw::PreferencesWindow::new();
    dialog.set_title(Some("Settings"));
    dialog.set_default_width(500);
    
    // General page
    let general_page = adw::PreferencesPage::new();
    general_page.set_title("General");
    general_page.set_icon_name(Some("preferences-system-symbolic"));
    
    // Output directory group
    let dir_group = adw::PreferencesGroup::new();
    dir_group.set_title("Default Output Directory");
    
    let current_dir = {
        let s = settings.lock().unwrap();
        s.default_output_dir.display().to_string()
    };
    
    let dir_row = adw::ActionRow::new();
    dir_row.set_title("Output Folder");
    dir_row.set_subtitle(&current_dir);
    
    let dir_button = gtk4::Button::new();
    dir_button.set_label("Choose...");
    dir_button.connect_clicked({
        let settings = settings.clone();
        move |_| {
            let dialog = gtk4::FileDialog::new();
            dialog.set_title("Select Output Directory");
            dialog.select_folder(None::<&gtk4::Window>, None::<&gio::Cancellable>, {
                let settings = settings.clone();
                move |result| {
                    if let Ok(folder) = result {
                        if let Some(path) = folder.path() {
                            let mut s = settings.lock().unwrap();
                            s.default_output_dir = path.clone();
                            println!("Output directory changed to: {}", path.display());
                        }
                    }
                }
            });
        }
    });
    dir_row.add_suffix(&dir_button);
    dir_group.add(&dir_row);
    general_page.add(&dir_group);
    
    dialog.add(&general_page);
    
    // Image page
    let img_page = adw::PreferencesPage::new();
    img_page.set_title("Images");
    img_page.set_icon_name(Some("image-x-generic-symbolic"));
    
    let img_group = adw::PreferencesGroup::new();
    img_group.set_title("Image Conversion");
    
    let img_formats = ["jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff"];
    let current_img = { let s = settings.lock().unwrap(); s.image_output_format.clone() };
    
    let img_dropdown = gtk4::DropDown::from_strings(&img_formats);
    if let Some(index) = img_formats.iter().position(|&f| f == current_img.as_str()) {
        img_dropdown.set_selected(index as u32);
    }
    
    let img_row = adw::ActionRow::new();
    img_row.set_title("Default Image Output Format");
    img_row.add_suffix(&img_dropdown);
    img_group.add(&img_row);
    img_page.add(&img_group);
    
    let settings_clone = settings.clone();
    img_dropdown.connect_selected_item_notify({
        let settings = settings_clone.clone();
        move |dropdown| {
            if let Some(item) = dropdown.selected_item() {
                if let Some(string_obj) = item.downcast_ref::<gtk4::StringObject>() {
                    let mut s = settings.lock().unwrap();
                    s.image_output_format = string_obj.string().to_string();
                }
            }
        }
    });
    
    dialog.add(&img_page);
    
    // Markdown page
    let md_page = adw::PreferencesPage::new();
    md_page.set_title("Markdown");
    md_page.set_icon_name(Some("text-x-markdown-symbolic"));
    
    let md_group = adw::PreferencesGroup::new();
    md_group.set_title("Markdown Conversion");
    
    let md_formats = ["html", "pdf"];
    let current_md = { let s = settings.lock().unwrap(); s.markdown_output_format.clone() };
    
    let md_dropdown = gtk4::DropDown::from_strings(&md_formats);
    if let Some(index) = md_formats.iter().position(|&f| f == current_md.as_str()) {
        md_dropdown.set_selected(index as u32);
    }
    
    let md_row = adw::ActionRow::new();
    md_row.set_title("Default Markdown Output Format");
    md_row.add_suffix(&md_dropdown);
    md_group.add(&md_row);
    md_page.add(&md_group);
    
    let settings_clone = settings.clone();
    md_dropdown.connect_selected_item_notify({
        let settings = settings_clone.clone();
        move |dropdown| {
            if let Some(item) = dropdown.selected_item() {
                if let Some(string_obj) = item.downcast_ref::<gtk4::StringObject>() {
                    let mut s = settings.lock().unwrap();
                    s.markdown_output_format = string_obj.string().to_string();
                }
            }
        }
    });
    
    dialog.add(&md_page);
    
    // Encoding page
    let enc_page = adw::PreferencesPage::new();
    enc_page.set_title("Encoding");
    enc_page.set_icon_name(Some("text-x-generic-symbolic"));
    
    let enc_group = adw::PreferencesGroup::new();
    enc_group.set_title("Text Encoding");
    
    let enc_from_dropdown = gtk4::DropDown::from_strings(&["utf-8", "latin1", "ascii", "utf-16le", "utf-16be", "windows-1252"]);
    let enc_row_from = adw::ActionRow::new();
    enc_row_from.set_title("Default Source Encoding");
    enc_row_from.add_suffix(&enc_from_dropdown);
    enc_group.add(&enc_row_from);
    
    let enc_to_dropdown = gtk4::DropDown::from_strings(&["utf-8", "latin1", "ascii", "utf-16le", "utf-16be", "windows-1252"]);
    let enc_row_to = adw::ActionRow::new();
    enc_row_to.set_title("Default Target Encoding");
    enc_row_to.add_suffix(&enc_to_dropdown);
    enc_group.add(&enc_row_to);
    
    enc_page.add(&enc_group);
    dialog.add(&enc_page);
    
    if let Some(window) = app.active_window() {
        dialog.set_transient_for(Some(&window));
    }
    dialog.present();
}

fn run_conversion_with_format(files: Vec<PathBuf>, conv_type: String, format: String, settings: Arc<Mutex<Settings>>) {
    let output_dir = { settings.lock().unwrap().default_output_dir.clone() };
    
    std::thread::spawn(move || {
        for file in &files {
            let output = build_output_path(file, &output_dir, &format);
            let args = build_conversion_args(file, &output, &conv_type, &format, &settings);
            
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
        
        show_notification("Conversion complete", &format!("Processed {} files to {}", files.len(), output_dir.display()));
    });
}

fn build_output_path(input: &PathBuf, output_dir: &PathBuf, format: &str) -> PathBuf {
    let filename = input.file_stem().unwrap_or_default();
    output_dir.join(format!("{}.{}", filename.to_string_lossy(), format))
}

fn build_conversion_args(input: &PathBuf, output: &PathBuf, conv_type: &str, _format: &str, settings: &Arc<Mutex<Settings>>) -> Vec<String> {
    let mut args = vec![];
    
    match conv_type {
        "image" => {
            args.push("image".to_string());
            args.push(input.to_string_lossy().to_string());
            args.push(output.to_string_lossy().to_string());
        }
        "markdown" => {
            args.push("markdown".to_string());
            args.push(input.to_string_lossy().to_string());
            args.push(output.to_string_lossy().to_string());
        }
        "encoding" => {
            let s = settings.lock().unwrap();
            args.push("encoding".to_string());
            args.push(input.to_string_lossy().to_string());
            args.push(output.to_string_lossy().to_string());
            args.push("--from".to_string());
            args.push(s.encoding_from.clone());
            args.push("--to".to_string());
            args.push(s.encoding_to.clone());
        }
        _ => {}
    }
    
    args
}

fn run_conversion(files: Vec<PathBuf>) {
    let settings = Arc::new(Mutex::new(Settings::default()));
    run_conversion_with_format(files, "image".to_string(), "jpg".to_string(), settings);
}

fn show_notification(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .arg(title)
        .arg(body)
        .arg("--icon=linux-file-converter")
        .status();
}