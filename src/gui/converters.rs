use crate::conversions::{EncodingConverter, ImageConverter, MarkdownConverter};
use crate::cli::{ImageFormat, MarkdownOutputFormat};
use crate::error::Result;
use glib::MainContext;
use gtk4::glib;
use std::path::PathBuf;
use std::sync::mpsc;

#[derive(Debug, Clone)]
pub enum ConversionTask {
    Image {
        input: PathBuf,
        output: PathBuf,
        format: Option<ImageFormat>,
        quality: u8,
    },
    Markdown {
        input: PathBuf,
        output: PathBuf,
        to: MarkdownOutputFormat,
        gfm: bool,
        toc: bool,
        css: Option<String>,
    },
    Encoding {
        input: PathBuf,
        output: PathBuf,
        from: String,
        to: String,
    },
}

#[derive(Debug, Clone)]
pub enum ConversionResult {
    Success(String),
    Error(String),
    Progress(f64),
}

pub fn run_conversion(task: ConversionTask, sender: glib::Sender<ConversionResult>) {
    let result = match task {
        ConversionTask::Image { input, output, format, quality } => {
            sender.send(ConversionResult::Progress(0.1)).ok();
            let converter = ImageConverter::new(format, quality, true);
            sender.send(ConversionResult::Progress(0.5)).ok();
            converter.convert(&input, &output)
                .map(|_| format!("Converted {} → {}", input.display(), output.display()))
                .map_err(|e| e.to_string())
        }
        ConversionTask::Markdown { input, output, to, gfm, toc, css } => {
            sender.send(ConversionResult::Progress(0.1)).ok();
            let converter = MarkdownConverter::new(to, gfm, toc, css);
            sender.send(ConversionResult::Progress(0.5)).ok();
            converter.convert(&input, &output)
                .map(|_| format!("Converted {} → {}", input.display(), output.display()))
                .map_err(|e| e.to_string())
        }
        ConversionTask::Encoding { input, output, from, to } => {
            sender.send(ConversionResult::Progress(0.1)).ok();
            let converter = EncodingConverter::new(&from, &to);
            sender.send(ConversionResult::Progress(0.5)).ok();
            converter.convert(&input, &output)
                .map(|_| format!("Converted {} ({} → {})", input.display(), from, to))
                .map_err(|e| e.to_string())
        }
    };

    match result {
        Ok(msg) => {
            sender.send(ConversionResult::Progress(1.0)).ok();
            sender.send(ConversionResult::Success(msg)).ok();
        }
        Err(e) => {
            sender.send(ConversionResult::Error(e)).ok();
        }
    }
}

pub fn run_batch_conversions(tasks: Vec<ConversionTask>, sender: glib::Sender<ConversionResult>) {
    let total = tasks.len() as f64;
    for (i, task) in tasks.into_iter().enumerate() {
        let progress = (i as f64) / total;
        sender.send(ConversionResult::Progress(progress)).ok();

        let (tx, rx) = mpsc::channel();
        let sender_clone = sender.clone();
        std::thread::spawn(move || {
            run_conversion(task, tx);
        });

        while let Ok(result) = rx.recv() {
            sender_clone.send(result).ok();
        }
    }
    sender.send(ConversionResult::Progress(1.0)).ok();
}