use std::env;
use std::fs;
use std::path::Path;
use asefile::{AsepriteFile};
use image::Rgb;

const TILE_DIM: usize = 8;
const TILE_BUF_SIZE: usize = TILE_DIM * TILE_DIM;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let animations_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("animations");

    if animations_dir.exists() && animations_dir.is_dir() {
        for entry in fs::read_dir(animations_dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();

            if path.is_file() {
                // Perform a function on each file in the animations folder
                println!("cargo:rerun-if-changed={}", path.display());
                process_file(&path, &out_dir);
            }
        }
    }
}

fn process_file(file_path: &Path, out_dir: &str) {
    // Example function: Copy the file to the OUT_DIR
    let file_name = file_path.file_name().unwrap();
    // let dest_path = Path::new(out_dir).join(file_name);

    let file = AsepriteFile::read_file(file_path).expect("Failed to read aseprite file");

    let mut tilesets = Vec::new();
    let mut durations = Vec::new();

    for i in 0..file.num_frames() {
        let frame = file.frame(i);
        let image = frame.image();
        let rgb_buffer: Vec<Rgb<u8>> = image
            .pixels()
            .map(|p| Rgb([p[0], p[1], p[2]]))
            .collect();

        tilesets.push(divide_into_tiles(rgb_buffer.as_slice()));
        durations.push(frame.duration());
    }

    let subdir_name = file_name.to_str().unwrap().trim_end_matches(".aseprite");
    let subdir_path = Path::new(out_dir).join(subdir_name);
    fs::create_dir_all(&subdir_path).expect("Failed to create subdirectory");

    for (tileset_index, tileset) in tilesets.iter().enumerate() {
        let tileset_dir = subdir_path.join(format!("tileset{}", tileset_index));
        fs::create_dir_all(&tileset_dir).expect("Failed to create tileset directory");

        for (tile_index, tile) in tileset.iter().enumerate() {
            let mut img = image::ImageBuffer::new(TILE_DIM as u32, TILE_DIM as u32);
            for (i, pixel) in tile.iter().enumerate() {
                let x = (i % TILE_DIM) as u32;
                let y = (i / TILE_DIM) as u32;
                img.put_pixel(x, y, *pixel);
            }

            let tile_path = tileset_dir.join(format!("tile{}.png", tile_index));
            img.save(tile_path).expect("Failed to save tile image");
        }
    }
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