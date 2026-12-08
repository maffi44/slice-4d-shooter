// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use wgpu::Backend;

pub struct Args
{
    pub graphic_backend: Option<Backend>,
    pub start_level: String,
}

pub fn read_args(supports_graphics_backend: bool) -> Args
{
    let mut args = std::env::args();
    let program = args.next().unwrap_or_default();
    let mut graphic_backend = None;
    let mut start_level = String::from("capture_the_flag_map");

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-b" | "--backend" if supports_graphics_backend => {
                let Some(value) = args.next() else { argument_error("Missing argument for backend option"); };
                graphic_backend = Some(match value.to_lowercase().as_str() {
                    "vulkan" => Backend::Vulkan,
                    "dx12" => Backend::Dx12,
                    "metal" => Backend::Metal,
                    "gl" => argument_error("OpenGL is no longer supported. Use a supported graphics backend."),
                    "webgpu" => argument_error("WebGPU requires a browser build; this client is native. Use vulkan, dx12 or metal."),
                    _ => argument_error(&format!("Unknown graphics backend: {value}")),
                });
            }
            "-l" | "-level" | "--l" | "--level" => {
                start_level = args.next().unwrap_or_else(|| argument_error("Missing argument for level option"));
            }
            "-v" | "--v" | "-version" | "--version" => {
                println!("Slice: 4D Shooter version: {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--help" | "-help" | "help" | "-h" | "--usage" | "-usage" | "usage" => {
                println!("Usage: {program} [OPTIONS]");
                println!("  -l, --level NAME       Load a level (default: capture_the_flag_map)");
                if supports_graphics_backend {
                    println!("  -b, --backend BACKEND  Select vulkan, dx12 or metal (default: automatic)");
                }
                println!("  -v, --version          Show current game version");
                println!("  -h, --help             Show this help message");
                std::process::exit(0);
            }
            _ => argument_error(&format!("Unknown argument: {arg}")),
        }
    }

    Args { graphic_backend, start_level }
}

fn argument_error(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}
