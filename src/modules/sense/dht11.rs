/*
    UMIDADE E TEMPERATURA DO AR
*/

use std::error::Error;
use rppal::gpio::{Gpio, IoPin, Mode};
use rppal_dht11::Dht11;

/// Struct do sensor DHT11
pub struct Dht11Sensor {
    sensor: Dht11,
}

impl Dht11Sensor {
    pub fn new(pin_num: u8) -> Result<Self, Box<dyn Error>> {
        let gpio = Gpio::new()?;
        let pin: IoPin = gpio.get(pin_num)?.into_io(Mode::Input);
        Ok(Dht11Sensor {
            sensor: Dht11::new(pin),
        })
    }

    pub fn read(&mut self) -> Result<(i16, i16), Box<dyn Error>> {
        let measurement = self.sensor.perform_measurement();
        Ok((measurement.humidity, measurement.temperature))
    }
}
