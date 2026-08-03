use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::cpu::{CpuChip8, HEIGHT, SCALE, WIDTH};
use minifb::{Key, Window, WindowOptions};

pub fn create_window(proc: &mut CpuChip8) {
    let mut window = Window::new(
        "CHIP-8",
        WIDTH * SCALE,
        HEIGHT * SCALE,
        WindowOptions::default(),
    )
    .unwrap();

    window.set_target_fps(144);

    let mut buffer = vec![0u32; WIDTH * SCALE * HEIGHT * SCALE];

    let keymap = [
        Key::X,
        Key::Key1,
        Key::Key2,
        Key::Key3,
        Key::Q,
        Key::W,
        Key::E,
        Key::A,
        Key::S,
        Key::D,
        Key::Z,
        Key::C,
        Key::Key4,
        Key::R,
        Key::F,
        Key::V,
    ];

    let mut last_timer = Instant::now();
    let cpu_delay = Duration::from_micros(2000); // 500Hz

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let start = Instant::now();

        for (i, key) in keymap.iter().enumerate() {
            proc.keys_[i] = window.is_key_down(*key);
        }

        proc.run_cycle();

        if last_timer.elapsed() >= Duration::from_millis(16) {
            proc.tick();
            last_timer = Instant::now();
        }
        if proc.draw_flag {
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    let color = if proc.display_[y * WIDTH + x] {
                        0x00FF00
                    } else {
                        0x000000
                    };

                    for sy in 0..SCALE {
                        for sx in 0..SCALE {
                            buffer[(y * SCALE + sy) * WIDTH * SCALE + (x * SCALE + sx)] = color;
                        }
                    }
                }
            }

            window
                .update_with_buffer(&buffer, WIDTH * SCALE, HEIGHT * SCALE)
                .unwrap();
            proc.draw_flag = false;
        }

        let elapsed = start.elapsed();

        if elapsed < cpu_delay {
            sleep(cpu_delay - elapsed);
        }
    }
}
