use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::fs::File;
use asefile::{AsepriteFile};
use image::Rgb;
use std::io::Write;

const TILE_DIM: usize = 8;
const TILE_BUF_SIZE: usize = TILE_DIM * TILE_DIM;

fn main() {
    // Put the linker script somewhere the linker can find it
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search={}", out_dir.display());

    // The file `memory.x` is loaded by cortex-m-rt's `link.x` script, which
    // is what we specify in `.cargo/config.toml` for Arm builds
    let memory_x = include_bytes!("memory.x");
    let mut f = File::create(out_dir.join("memory.x")).unwrap();
    f.write_all(memory_x).unwrap();
    println!("cargo:rerun-if-changed=memory.x");

    // The file `rp235x_riscv.x` is what we specify in `.cargo/config.toml` for
    // RISC-V builds
    let rp235x_riscv_x = include_bytes!("rp235x_riscv.x");
    let mut f = File::create(out_dir.join("rp235x_riscv.x")).unwrap();
    f.write_all(rp235x_riscv_x).unwrap();
    println!("cargo:rerun-if-changed=rp235x_riscv.x");

    println!("cargo:rerun-if-changed=animations/beep_anim.aseprite");

    // Our animation files
    let animations_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("animations");

    if animations_dir.exists() && animations_dir.is_dir() {
        for entry in fs::read_dir(animations_dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();

            if path.is_file() {
                // Perform a function on each file in the animations folder
                println!("cargo:rerun-if-changed={}", path.display());
                process_file(&path, out_dir.as_path().to_str().expect("Failed to convert OUT_DIR path to str"));
            }
        }
    }
}

fn process_file(file_path: &Path, out_dir: &str) {
    
    let file_name = file_path.file_name().unwrap();
    let file = AsepriteFile::read_file(file_path).expect("Failed to read aseprite file");

    let mut frames_data = Vec::new();

    for i in 0..file.num_frames() {
        let frame = file.frame(i);
        let image = frame.image();
        let rgb_buffer: Vec<Rgb<u8>> = image
            .pixels()
            .map(|p| Rgb([p[0], p[1], p[2]]))
            .collect();

        let tiles = divide_into_tiles(rgb_buffer.as_slice())
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !matches!(i, 1 | 2 | 3 | 4))
            .map(|(_, tile)| tile)
            .collect::<Vec<_>>();
        
        frames_data.push((frame.duration(), tiles));
    }

    let animation_name = file_name.to_str().unwrap().trim_end_matches(".aseprite");
    let num_tiles = if !frames_data.is_empty() { frames_data[0].1.len() } else { 0 };
    
    // Generate Rust code for the animation
    let mut rust_code = String::new();
    rust_code.push_str("use rgb::RGB8;\n\n");
    rust_code.push_str(&format!("const TILE_DIM: usize = {};\n", TILE_DIM));
    rust_code.push_str(&format!("const TILE_BUF_SIZE: usize = {};\n\n", TILE_BUF_SIZE));
    
    rust_code.push_str("#[derive(Clone, Copy)]\n");
    rust_code.push_str(&format!("pub struct AnimationFrame<const TILES: usize> {{\n"));
    rust_code.push_str("    pub delay: usize,\n");
    rust_code.push_str("    pub tiles: [[RGB8; TILE_BUF_SIZE]; TILES],\n");
    rust_code.push_str("}\n\n");
    
    rust_code.push_str("#[derive(Clone, Copy)]\n");
    rust_code.push_str(&format!("pub struct Animation<const FRAMES: usize, const TILES: usize> {{\n"));
    rust_code.push_str("    pub frames: [AnimationFrame<TILES>; FRAMES],\n");
    rust_code.push_str("}\n\n");
    
    rust_code.push_str(&format!("pub const {}: Animation<{}, {}> = Animation {{\n", 
        animation_name.to_uppercase(), frames_data.len(), num_tiles));
    rust_code.push_str("    frames: [\n");
    
    for (delay, tiles) in frames_data {
        rust_code.push_str(&format!("        AnimationFrame {{\n"));
        rust_code.push_str(&format!("            delay: {},\n", delay));
        rust_code.push_str("            tiles: [\n");
        
        for tile in tiles {
            rust_code.push_str("                [");
            for (i, pixel) in tile.iter().enumerate() {
                rust_code.push_str(&format!("RGB8::new({}, {}, {})", pixel.0[0], pixel.0[1], pixel.0[2]));
                if i < tile.len() - 1 {
                    rust_code.push_str(", ");
                }
            }
            rust_code.push_str("],\n");
        }
        
        rust_code.push_str("            ],\n");
        rust_code.push_str("        },\n");
    }
    
    rust_code.push_str("    ],\n");
    rust_code.push_str("};\n");
    
    // Write the generated Rust code to a file
    let output_file = Path::new(out_dir).join(format!("{}.rs", animation_name));
    let mut file = fs::File::create(output_file).expect("Failed to create output file");
    file.write_all(rust_code.as_bytes()).expect("Failed to write Rust code");
}

fn divide_into_tiles(buffer: &[Rgb<u8>]) -> Vec<[Rgb<u8>; TILE_BUF_SIZE]> {
    let mut tiles = Vec::new();

    for tile_y in 0..(16 / TILE_DIM) {
        for tile_x in 0..(48 / TILE_DIM) {
            let mut tile = [Rgb ([0u8; 3]); TILE_BUF_SIZE];
            for y in 0..TILE_DIM {
                for x in 0..TILE_DIM {
                    let src_x = tile_x * TILE_DIM + x;
                    let src_y = tile_y * TILE_DIM + y;
                    tile[y * TILE_DIM + x] = buffer[src_y * 48 + src_x];
                }
            }
            tiles.push(tile);
        }
    }
    tiles
}