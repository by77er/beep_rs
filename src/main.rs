#![no_std]
#![no_main]

use cortex_m::delay;
use embassy_rp::{self as hal, bind_interrupts, peripherals::PIO0, pio::{InterruptHandler, Pio}, pio_programs::ws2812::{PioWs2812, PioWs2812Program}};
use embassy_executor::Spawner;
use embassy_rp::block::ImageDef;
use embassy_time::Timer;
use smart_leds::{hsv::{hsv2rgb, Hsv}};
use {defmt_rtt as _, panic_probe as _};
use embassy_rp::peripherals::PIO2;
use defmt::debug;

include!(concat!(env!("OUT_DIR"), "/beep_anim.rs"));

const BRIGHTNESS: f32 = 0.1;
const NUM_LEDS: usize = 64 * 10;
const HALF_SIZE: usize = NUM_LEDS / 2;

/// Tell the Boot ROM about our application
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = hal::block::ImageDef::secure_exe();

bind_interrupts!(struct Irqs {
    PIO2_IRQ_0 => InterruptHandler<PIO2>;
    PIO0_IRQ_0 => InterruptHandler<PIO0>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_rp::init(Default::default());
    
    
    let Pio { common: mut common2, sm0: sm02, .. } = Pio::new(p.PIO0, Irqs);
    let program = PioWs2812Program::new(&mut common2);
    let mut ws2812_l = PioWs2812::new(&mut common2, sm02, p.DMA_CH1, p.PIN_2, &program);

    let Pio { common: mut common2, sm0: sm02, .. } = Pio::new(p.PIO2, Irqs);
    let program = PioWs2812Program::new(&mut common2);
    let mut ws2812_r = PioWs2812::new(&mut common2, sm02, p.DMA_CH0, p.PIN_28, &program);

    let mut buffer = [RGB8::new(0, 0, 5); NUM_LEDS];

    let (left, right) = buffer.split_at_mut(HALF_SIZE);
    let left: &mut [RGB8; HALF_SIZE] = left.try_into().unwrap();
    let right: &mut [RGB8; HALF_SIZE] = right.try_into().unwrap();
    ws2812_r.write(right).await;
    ws2812_l.write(left).await;

    let mut t = 0usize;

    loop {
        for (i, frame) in BEEP_ANIM.frames.iter().enumerate() {

            apply_animation_frame(&frame, &mut buffer);

            for pixel in buffer.iter_mut() {
                pixel.r = (pixel.r as f32 * BRIGHTNESS) as u8;
                pixel.g = (pixel.g as f32 * BRIGHTNESS) as u8;
                pixel.b = (pixel.b as f32 * BRIGHTNESS) as u8;
            }

            color_cheek(t, &mut buffer[TILE_BUF_SIZE * 3..TILE_BUF_SIZE * 4]);
            color_cheek(t, &mut buffer[TILE_BUF_SIZE * 6..TILE_BUF_SIZE * 7]);
    
            let timer = Timer::after_millis(frame.delay as u64);

            let (left, right) = buffer.split_at_mut(HALF_SIZE);
            let left: &mut [RGB8; HALF_SIZE] = left.try_into().unwrap();
            let right: &mut [RGB8; HALF_SIZE] = right.try_into().unwrap();
            ws2812_r.write(right).await;
            ws2812_l.write(left).await;
    
            timer.await;
            t = t.wrapping_add(frame.delay);
        }
    }
}

fn color_cheek(t: usize, dst: &mut [RGB8]) {
    let mut cheek_buf = [RGB8::default(); 64];

    for y in 1..7 {
        for x in 1..7 {
            cheek_buf[y * 8 + x] = hsv2rgb(Hsv {
                hue: 175,
                sat: 255,
                val: 255
            });
        }
    }

    convert_tile(&cheek_buf, dst, Rotation::R0);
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

fn apply_animation_frame(frame: &AnimationFrame<8>, dst: &mut [RGB8; NUM_LEDS]) -> () {
    for (i, tile) in frame.tiles.iter().enumerate() {
        let (rotation, offset) = match i {
            0 => (Rotation::R90, 5),
            1 => (Rotation::R270, 4),
            2 => (Rotation::R0, 7),
            3 => (Rotation::R0, 8),
            4 => (Rotation::R0, 9),
            5 => (Rotation::R0, 0),
            6 => (Rotation::R0, 1),
            7 => (Rotation::R0, 2),
            _ => continue
        };
        convert_tile(tile, &mut dst[TILE_BUF_SIZE * offset..TILE_BUF_SIZE * offset + TILE_BUF_SIZE], rotation);
    }
}

#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [embassy_rp::binary_info::EntryAddr; 4] = [
    embassy_rp::binary_info::rp_program_name!(c"Beep!"),
    embassy_rp::binary_info::rp_program_description!(
        c"Beep's main loop"
    ),
    embassy_rp::binary_info::rp_cargo_version!(),
    embassy_rp::binary_info::rp_program_build_attribute!(),
];