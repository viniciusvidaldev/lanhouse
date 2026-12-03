pub struct ReadBuf {
    data: Vec<u8>,
    start: usize,
    end: usize,
}

impl ReadBuf {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            data: vec![0; cap],
            start: 0,
            end: 0,
        }
    }

    pub fn filled(&self) -> &[u8] {
        &self.data[self.start..self.end]
    }

    pub fn consume(&mut self, n: usize) {
        self.start += n;
        if self.start == self.end {
            self.start = 0;
            self.end = 0;
        }
    }

    fn tailroom(&self) -> usize {
        self.data.len() - self.end
    }

    pub fn spare(&mut self, min: usize) -> &mut [u8] {
        if self.tailroom() < min && self.start > 0 {
            self.data.copy_within(self.start..self.end, 0);
            self.end -= self.start; // self.start represents the shift left amount
            self.start = 0;
        }
        if self.tailroom() < min {
            self.data.resize(self.end + min, 0);
        }
        &mut self.data[self.end..]
    }

    pub fn commit(&mut self, n: usize) {
        self.end += n;
    }
}
