//! Decode a `.psp` file and write its composite image, or one layer, as a PPM.
//!
//! ```text
//! cargo run -p psp-format --example decode -- Images/Guitar.psp guitar.ppm
//! cargo run -p psp-format --example decode -- Images/Guitar.psp layer.ppm 1
//! ```
//!
//! The optional third argument is a layer index (0 is the bottom layer). Without
//! it the full-size composite image is written. PPM is used because it needs no
//! encoder dependency; convert it with any image tool to look at the result.

use std::process::ExitCode;

use psp_format::{decode_composite, decode_layers, parse};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.first() else {
        eprintln!("usage: decode <file.psp> <out.ppm> [layer index]");
        return ExitCode::from(2);
    };
    let Some(out_path) = args.get(1) else {
        eprintln!("usage: decode <file.psp> <out.ppm> [layer index]");
        return ExitCode::from(2);
    };
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("{path}: read error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let file = match parse(&bytes) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{path}: parse error: {error}");
            return ExitCode::FAILURE;
        }
    };

    let (width, height, rgba) = match args.get(2).and_then(|index| index.parse::<usize>().ok()) {
        Some(index) => match decode_layers(&file) {
            Ok(layers) => {
                let Some(layer) = layers.get(index) else {
                    eprintln!("{path}: no layer {index} (the file has {})", layers.len());
                    return ExitCode::FAILURE;
                };
                let Some(rgba) = layer.rgba.clone() else {
                    eprintln!("{path}: layer {index} ({}) stores no raster pixels", layer.name);
                    return ExitCode::FAILURE;
                };
                let Some((width, height)) = layer.dimensions() else {
                    eprintln!("{path}: layer {index} has a negative rectangle");
                    return ExitCode::FAILURE;
                };
                (width, height, rgba)
            }
            Err(error) => {
                eprintln!("{path}: layer decode error: {error}");
                return ExitCode::FAILURE;
            }
        },
        None => match decode_composite(&file) {
            Ok(Some(composite)) => (composite.width, composite.height, composite.rgba),
            Ok(None) => {
                eprintln!("{path}: the file stores no composite image");
                return ExitCode::FAILURE;
            }
            Err(error) => {
                eprintln!("{path}: composite decode error: {error}");
                return ExitCode::FAILURE;
            }
        },
    };

    let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
    ppm.reserve((width as usize).saturating_mul(height as usize).saturating_mul(3));
    for pixel in rgba.as_chunks::<4>().0 {
        ppm.extend_from_slice(&pixel[..3]);
    }
    if let Err(error) = std::fs::write(out_path, ppm) {
        eprintln!("{out_path}: write error: {error}");
        return ExitCode::FAILURE;
    }
    println!("{path}: {width}x{height} written to {out_path}");
    ExitCode::SUCCESS
}
