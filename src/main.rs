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

// Gpio uses BCM pin numbering. BCM GPIO 23 is tied to physical pin 16.
const GPIO_LED: u8 = 23;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Blinking an LED on a {}.", DeviceInfo::new()?.model());

    // let mut pin = Gpio::new()?.get(GPIO_LED)?.into_output();

    
loop {
    println!("LED on");
    io::stdout().flush().unwrap();
    thread::sleep(Duration::from_millis(1000));

    println!("LED off");
    io::stdout().flush().unwrap();
    thread::sleep(Duration::from_millis(1000));
}

    Ok(())
}