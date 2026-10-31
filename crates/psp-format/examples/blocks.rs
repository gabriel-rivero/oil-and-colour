//! Print the container structure of one or more `.psp` files.
//!
//! ```text
//! cargo run -p psp-format --example blocks -- corpus/psp7/Images/Logo.psp
//! ```
//!
//! For each file: the format version, every top-level block (kind, raw
//! identifier, offset, payload length) and the general image attributes when the
//! first block carries them. Exit code 1 if any file fails to parse, so it can be
//! used as a corpus smoke test.

use std::process::ExitCode;

use psp_format::{BlockKind, Compression, GeneralImageAttributes, parse};

fn kind_label(kind: BlockKind) -> String {
    format!("{kind:?}")
}

fn compression_label(raw: u16) -> String {
    match Compression::from_raw(raw) {
        Compression::Uncompressed => "none".to_owned(),
        Compression::Rle => "rle".to_owned(),
        Compression::Lz77 => "lz77".to_owned(),
        Compression::Jpeg => "jpeg".to_owned(),
        Compression::Unknown(value) => format!("unknown({value})"),
        _ => format!("unsupported({raw})"),
    }
}

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() {
        eprintln!("usage: blocks <file.psp> [more.psp ...]");
        return ExitCode::from(2);
    }

    let mut failures = 0usize;
    for path in &paths {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                println!("{path}: read error: {error}");
                failures += 1;
                continue;
            }
        };

        let file = match parse(&bytes) {
            Ok(file) => file,
            Err(error) => {
                println!("{path}: PARSE ERROR: {error}");
                failures += 1;
                continue;
            }
        };

        let version = file.version();
        let application = version.application().unwrap_or("unknown application");
        println!("{path}: format {}.{} ({application}), {} bytes, {} blocks", version.major, version.minor, bytes.len(), file.blocks().len());

        for block in file.blocks() {
            println!("  {:<24} id={:<3} off={:<8} len={}", kind_label(block.kind), block.raw_type, block.offset, block.payload.len());
        }

        if let Some(first) = file.blocks().first() {
            match GeneralImageAttributes::parse(first, version) {
                Ok(attributes) => println!(
                    "  image: {}x{}, {} bpp, {} planes, {} colours, {} layer(s), compression {}, {}",
                    attributes.width,
                    attributes.height,
                    attributes.bit_depth,
                    attributes.plane_count,
                    attributes.color_count,
                    attributes.layer_count,
                    compression_label(attributes.compression),
                    if attributes.greyscale { "greyscale" } else { "colour" }
                ),
                Err(error) => println!("  attributes: {error}"),
            }
        }
    }

    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        println!("{failures} file(s) failed");
        ExitCode::FAILURE
    }
}
