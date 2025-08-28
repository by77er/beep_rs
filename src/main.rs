include!(concat!(env!("OUT_DIR"), "/beep_anim.rs"));

const BRIGHTNESS: f32 = 0.3;

fn main() {

    let mut buffer: [RGB8; 640] = [RGB8::new(0, 0, 0); 640];

    for frame in BEEP_ANIM.frames {

        apply_animation_frame(&frame, &mut buffer);
        
        for pixel in buffer.iter_mut() {
            pixel.r = (pixel.r as f32 * BRIGHTNESS) as u8;
            pixel.g = (pixel.g as f32 * BRIGHTNESS) as u8;
            pixel.b = (pixel.b as f32 * BRIGHTNESS) as u8;
        }

        println!("{:?}", buffer);

        std::thread::sleep(std::time::Duration::from_millis(frame.delay as u64));
        
    }

    

}

enum Rotation {
    R0,
    R90,
    R180,
    R270
}

fn convert_tile<T: Copy>(src: &[T], dst: &mut [T], rotation: Rotation) -> () {
    for y in 0..TILE_DIM {
        for x in 0..TILE_DIM {
            
            let idx = if x % 2 == 0 {
                x * TILE_DIM + y
            } else {
                x * TILE_DIM + 7 - y
            };

            let (src_x, src_y) = match rotation {
                Rotation::R0 => (x, y),
                Rotation::R90 => (y, TILE_DIM - 1 - x),
                Rotation::R180 => (TILE_DIM - 1 - x, TILE_DIM - 1 - y),
                Rotation::R270 => (TILE_DIM - 1 - y, x),
            };

            dst[idx] = src[TILE_DIM * src_y + src_x];
        }
    }
}

fn apply_animation_frame(frame: &AnimationFrame<8>, dst: &mut [RGB8; TILE_BUF_SIZE * 10]) -> () {
    for (i, tile) in frame.tiles.iter().enumerate() {
        let (rotation, offset) = match i {
            0 => (Rotation::R90, 0),
            7 => (Rotation::R270, 8),
            t => (Rotation::R0, t + 2),
        };
        convert_tile(tile, &mut dst[TILE_BUF_SIZE * offset..TILE_BUF_SIZE * offset + TILE_BUF_SIZE], rotation);
    }
}