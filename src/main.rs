const TILE_DIM: usize = 8;
const TILE_BUF_SIZE: usize = TILE_DIM * TILE_DIM;

fn main() {

    let mut src = [0usize; TILE_BUF_SIZE];
    let mut dst = [0usize; TILE_BUF_SIZE];

    for (idx, val) in src.iter_mut().enumerate() {
        *val = idx;
    }

    convert_tile(&src, &mut dst, Rotation::R270);

    println!("src:");
    for row in src.chunks(TILE_DIM) {
        println!("{:2?}", row);
    }

    println!("dst:");
    for row in dst.chunks(TILE_DIM) {
        println!("{:2?}", row);
    }

}

type Pixel = u8;

struct AnimationFrame<const TILES: usize> {
    delay: usize,
    tiles: [[Pixel; TILE_DIM]; TILES],
}

struct Animation<const TILES: usize> {
    
}

enum Rotation {
    R0,
    R90,
    R180,
    R270
}

fn convert_tile<T: Copy>(src: &[T; TILE_BUF_SIZE], dst: &mut [T; TILE_BUF_SIZE], rotation: Rotation) -> () {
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