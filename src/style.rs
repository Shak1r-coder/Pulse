#[derive(Debug, PartialEq)]
pub struct Style {
    pub colors: [u32; 7],
    pub mask: u32,
    pub opacity: u32,
    pub size: u32,
    pub corner: u32,
    pub compact: bool,
    pub oled: bool,
    pub oled_opacity: u32,
    pub layout: u32,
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
            oled: false,
            oled_opacity: 50,
            layout: 3,
        }
    }
}
impl Style {
    pub fn alpha(&self) -> u32 {
        if self.oled {
            self.oled_opacity
        } else {
            self.opacity
        }
    }
    pub fn set_alpha(&mut self, value: u32) {
        if self.oled {
            self.oled_opacity = value.clamp(5, 100)
        } else {
            self.opacity = value.clamp(5, 100)
        }
    }
    pub fn preset(&mut self, layout: u32) {
        self.compact = layout == 0;
        self.layout = layout;
        self.mask = if layout == 3 { 63 } else { 29 };
    }
    pub fn offset(&self, minute: u64) -> (i32, i32) {
        if !self.oled {
            return (0, 0);
        }
        // Follow a square in two-pixel steps, staying within the corner margin.
        let t = (minute % 32) as i32;
        match t {
            0..=7 => (-8 + t * 2, -8),
            8..=15 => (8, -8 + (t - 8) * 2),
            16..=23 => (8 - (t - 16) * 2, 8),
            _ => (-8, 8 - (t - 24) * 2),
        }
    }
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
        values.extend([self.oled as u32, self.oled_opacity, self.layout]);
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
        if !matches!(a.len(), 12 | 15)
            || !(1..64).contains(&a[0])
            || !(5..=100).contains(&a[1])
            || !(14..=26).contains(&a[2])
            || a[3] > 3
            || a[4] > 1
            || a[5..12].iter().any(|n| *n > 0xffffff)
        {
            return None;
        }
        if a.len() == 15 && (a[12] > 1 || !(5..=100).contains(&a[13]) || a[14] > 3) {
            return None;
        }
        Some(Self {
            mask: a[0],
            opacity: a[1],
            size: a[2],
            corner: a[3],
            compact: a[4] != 0,
            colors: a[5..12].try_into().ok()?,
            oled: a.get(12) == Some(&1),
            oled_opacity: a.get(13).copied().unwrap_or(a[1].min(50)),
            layout: a.get(14).copied().unwrap_or(1),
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

#[test]
fn oled_profiles() {
    let mut s = Style::parse("63 88 18 0 0 1 2 3 4 5 6 7").unwrap();
    assert_eq!(s.offset(1), (0, 0));
    s.oled = true;
    assert_eq!(s.alpha(), 50);
    s.set_alpha(5);
    for i in 0..64 {
        let (x, y) = s.offset(i);
        let (xx, yy) = s.offset(i + 1);
        assert!(x.abs() <= 8 && y.abs() <= 8);
        assert_eq!((x - xx).abs() + (y - yy).abs(), 2);
    }
    s.preset(2);
    let mut t = Style::parse(&s.encode()).unwrap();
    assert_eq!(t.alpha(), 5);
    t.oled = false;
    assert_eq!(t.alpha(), 88);
    assert_eq!(t.layout, 2);
}
