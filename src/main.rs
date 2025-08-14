// PARA O CROSS COMPILE PARA A RPI ZERO 2W (PI OS LITE 32 bits)

// rustup target add armv7-unknown-linux-gnueabihf (adiciona o target a buildtree do rustc)
// sudo apt install gcc-arm-linux-gnueabihf (instala o compilador gcc->arm)
// cargo install cross (“Zero setup” cross compilation and “cross testing” of Rust crates)

// compilar             compilar e rodar localmente 
// cargo build          cargo run

// compilar para RPI 
// cross build --target armv7-unknown-linux-gnueabihf --release

use std::error::Error;
use std::thread;
use std::time::Duration;

use rppal::gpio::Gpio;
use rppal::system::DeviceInfo;

use std::io::{self, Write};
mod m; 
use m::led::Led;


fn main() -> Result<(), Box<dyn Error>> {
    println!("Blinking an LED on a {}.", DeviceInfo::new()?.model());

    let mut led = Led::new();
    
    loop {
        println!("{}",led.state());
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(1000));
        led.change();
    }

    Ok(())
}