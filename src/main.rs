use linux_file_converter::{cli, conversions, error};

use cli::{Cli, Commands, ImageArgs, MarkdownArgs, EncodingArgs, CompletionsArgs};
use conversions::{Converter, ImageConverter, MarkdownConverter, EncodingConverter};
use error::Result;
use clap::{Parser, CommandFactory};
use std::process;

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Image(args) => handle_image(args),
        Commands::Markdown(args) => handle_markdown(args),
        Commands::Encoding(args) => handle_encoding(args),
        Commands::Completions(args) => handle_completions(args),
    }
}

fn handle_image(args: ImageArgs) -> Result<()> {
    let converter = ImageConverter::new(args.format, args.quality, args.preserve_metadata);
    converter.convert(&args.input, &args.output)?;
    println!("✓ Converted {} → {}", args.input.display(), args.output.display());
    Ok(())
}

fn handle_markdown(args: MarkdownArgs) -> Result<()> {
    let css = args.css.as_ref().map(|p| p.display().to_string());
    let converter = MarkdownConverter::new(args.to, args.gfm, args.toc, css);
    converter.convert(&args.input, &args.output)?;
    println!("✓ Converted {} → {}", args.input.display(), args.output.display());
    Ok(())
}

fn handle_encoding(args: EncodingArgs) -> Result<()> {
    if args.list_encodings {
        println!("Supported encodings:");
        for (name, desc) in EncodingConverter::list_encodings() {
            println!("  {:<20} {}", name, desc);
        }
        return Ok(());
    }

    let input = args.input.ok_or_else(|| crate::error::ConversionError::InvalidInput("Input file required".into()))?;
    let output = args.output.ok_or_else(|| crate::error::ConversionError::InvalidInput("Output file required".into()))?;
    let from = args.from.ok_or_else(|| crate::error::ConversionError::InvalidInput("Source encoding required".into()))?;
    let to = args.to.ok_or_else(|| crate::error::ConversionError::InvalidInput("Target encoding required".into()))?;

    let converter = EncodingConverter::new(&from, &to)?;
    converter.convert(&input, &output)?;
    println!("✓ Converted {} ({} → {})", input.display(), from, to);
    Ok(())
}

fn handle_completions(args: CompletionsArgs) -> Result<()> {
    let mut cmd = Cli::command();
    clap_complete::generate(args.shell, &mut cmd, "fc", &mut std::io::stdout());
    Ok(())
}