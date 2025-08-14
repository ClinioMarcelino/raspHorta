pub struct Led {
    is_on: bool,
}

impl Led {
    pub fn new() -> Self {
        Led { is_on: true }
    }

    pub fn state(&self) -> &str {
        if self.is_on {
            "on"
        } else {
            "off"
        }
    }

    pub fn change(&mut self) {
        self.is_on = !self.is_on;
    }
}