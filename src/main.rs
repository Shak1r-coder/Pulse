#![cfg_attr(windows, windows_subsystem = "windows")]
use std::collections::VecDeque;
mod live;
mod session;
mod style;
mod update;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    win::run()
}
#[cfg(not(windows))]
fn main() {
    println!("Requires Windows x64")
}
fn low(times: &VecDeque<f64>) -> Option<f64> {
    if times.len() < 100 {
        return None;
    }
    let mut sorted: Vec<_> = times.iter().copied().collect();

    let n = sorted.len().div_ceil(100);
    sorted.select_nth_unstable_by(n, |a, b| b.total_cmp(a));
    Some(1000. * n as f64 / sorted[..n].iter().sum::<f64>())
}
#[test]
fn slow_frames() {
    let mut v = VecDeque::from(vec![10.; 99]);
    assert_eq!(low(&v), None);
    v.push_back(50.);
    assert_eq!(low(&v), Some(20.));
}
