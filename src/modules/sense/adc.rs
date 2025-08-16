/*
    AdC
*/
use rppal::gpio::{Gpio, InputPin};
use std::error::Error;

/// Struct do sensor de umidade do solo (modo digital D0)
pub struct AdC {
    pin: InputPin,
}

impl AdC {
    /// Cria uma nova instância do sensor
    pub fn new(pin_num: u8) -> Result<Self, Box<dyn Error>> {
        let pin = Gpio::new()?.get(pin_num)?.into_input();
        Ok(Self { pin })
    }

    /// Lê o estado do sensor
    /// Retorna `true` para seco e `false` para úmido
    pub fn read(&self) -> bool {
        self.pin.is_high()
    }
}
