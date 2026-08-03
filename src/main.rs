mod cpu;
mod window;
use cpu::CpuChip8;
use window::create_window;
const GAMEPATH: &str = "test.ch8";

fn main() {
    let mut proc = CpuChip8::init(GAMEPATH);
    create_window(&mut proc);
}
