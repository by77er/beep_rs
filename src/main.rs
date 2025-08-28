const TILE_DIM: usize = 8;
const TILE_BUF_SIZE: usize = TILE_DIM * TILE_DIM;

fn main() {

    let frame = AnimationFrame {
        delay: 100,
        tiles: {
            let mut tiles = [[0; TILE_BUF_SIZE]; 10];
            for (i, tile) in tiles.iter_mut().enumerate() {
            for pixel in tile.iter_mut() {
                *pixel = i as Pixel;
            }
            }
            tiles
        },
    };

    let mut buffer = [0; TILE_BUF_SIZE * 10];

    apply_animation_frame(&frame, &mut buffer);

}

type Pixel = u8;

struct AnimationFrame<const TILES: usize> {
    delay: usize,
    tiles: [[Pixel; TILE_BUF_SIZE]; TILES],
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

fn apply_animation_frame(frame: &AnimationFrame<10>, dst: &mut [Pixel; TILE_BUF_SIZE * 10]) -> () {
    for (i, tile) in frame.tiles.iter().enumerate() {
        let rotation = match i {
            0 | 9 => Rotation::R90,
            _ => Rotation::R0,
        };
        convert_tile(tile, &mut dst[i * TILE_BUF_SIZE..(i+1) * TILE_BUF_SIZE], rotation);
    }
}