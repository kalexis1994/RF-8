//! Ordered MIDI keys with a fixed capacity, including keys held by a pedal.
#[derive(Clone, Copy)]
pub(crate) struct HeldKeys {
    order: [u8; 128],
    count: usize,
}

impl Default for HeldKeys {
    fn default() -> Self {
        Self {
            order: [0; 128],
            count: 0,
        }
    }
}

impl HeldKeys {
    pub fn notes(&self) -> &[u8] {
        &self.order[..self.count]
    }

    pub fn press(&mut self, key: u8) {
        if key < 128 && !self.notes().contains(&key) {
            self.order[self.count] = key;
            self.count += 1;
        }
    }

    pub fn truncate(&mut self, capacity: usize) {
        self.count = self.count.min(capacity);
    }

    pub fn clear(&mut self) {
        self.count = 0;
    }

    pub fn release(&mut self, key: u8) {
        self.retain(|held| held != key);
    }

    pub fn retain(&mut self, keep: impl Fn(u8) -> bool) {
        let mut count = 0;
        for i in 0..self.count {
            let key = self.order[i];
            if keep(key) {
                self.order[count] = key;
                count += 1;
            }
        }
        self.count = count;
    }
}
