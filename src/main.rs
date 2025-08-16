// PARA O CROSS COMPILE PARA A RPI ZERO 2W (PI OS LITE 32 bits)

// rustup target add armv7-unknown-linux-gnueabihf (adiciona o target a buildtree do rustc)
// sudo apt install gcc-arm-linux-gnueabihf (instala o compilador gcc->arm)
// cargo install cross (“Zero setup” cross compilation and “cross testing” of Rust crates)

// compilar             compilar e rodar localmente 
// cargo build          cargo run

// compilar para RPI 
// cross build --target armv7-unknown-linux-gnueabihf --release
mod modules;
use std::io::{self, Write};

use std::{error::Error, thread, time::Duration};
use modules::sense::{dht11::Dht11Sensor, adc::AdC};
use rppal::system::DeviceInfo;


const DHT11_PIN: u8 = 4; // GPIO4
const SOLO_H_PIN: u8 = 3; // GPIO3

fn main() -> Result<(), Box<dyn Error>> {
    println!("Blinking an LED on a {}.", DeviceInfo::new()?.model());

    let mut dht = Dht11Sensor::new(DHT11_PIN)?;
    let mut soil_humidity = AdC::new(SOLO_H_PIN)?;
    
   loop {
        match dht.read() {
            Ok((humidity, temperature)) => {
                println!("Umidade: {:.1} %, Temperatura: {:.1} °C", humidity, temperature);
            }
            Err(e) => {
                eprintln!("Erro ao ler o sensor: {}", e);
            }
        }
        thread::sleep(Duration::from_secs(2));
    }

    Ok(())
}

fn flush_out(){
    io::stdout().flush().unwrap();
    thread::sleep(Duration::from_millis(1000));
}
