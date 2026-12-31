#[derive(Debug, PartialEq)]
pub struct Style {
    pub colors: [u32; 7],
    pub mask: u32,
    pub opacity: u32,
    pub size: u32,
    pub corner: u32,
    pub compact: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            colors: [
                0x4ce6b3, 0xa0b2c9, 0x64c8ff, 0xffbc76, 0xc2a1ff, 0xff9ebb, 0x0b1019,
            ],
            mask: 63,
            opacity: 88,
            size: 18,
            corner: 0,
            compact: false,
        }
    }
}
impl Style {
    pub fn shown(&self, row: usize) -> bool {
        if self.compact {
            return row == 0;
        }
        self.mask & (1 << row) != 0
    }
    pub fn toggle(&mut self, row: usize) {
        self.compact = false;
        let mask = self.mask ^ (1 << row);
        if mask != 0 {
            self.mask = mask;
        }
    }
    pub fn encode(&self) -> String {
        let mut values = vec![
            self.mask,
            self.opacity,
            self.size,
            self.corner,
            self.compact as u32,
        ];
        values.extend(self.colors);
        values
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn parse(s: &str) -> Option<Self> {
        let a: Vec<u32> = s
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        if a.len() != 12
            || !(1..64).contains(&a[0])
            || !(15..=100).contains(&a[1])
            || !(14..=26).contains(&a[2])
            || a[3] > 3
            || a[4] > 1
            || a[5..].iter().any(|n| *n > 0xffffff)
        {
            return None;
        }
        Some(Self {
            mask: a[0],
            opacity: a[1],
            size: a[2],
            corner: a[3],
            compact: a[4] != 0,
            colors: a[5..].try_into().ok()?,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let mut s = Style::default();
        s.colors[2] = 0x123456;
        s.opacity = 48;
        s.size = 24;
        s.toggle(1);
        assert!(!s.shown(1));
        assert_eq!(Style::parse(&s.encode()), Some(s));
        assert!(Style::parse("0 200").is_none());
    }
    #[test]
    fn visible_row() {
        let mut s = Style::default();
        for i in 0..6 {
            s.toggle(i)
        }
        assert!(s.shown(5));
        s.compact = true;
        assert!(s.shown(0) && !s.shown(5));
    }
}
