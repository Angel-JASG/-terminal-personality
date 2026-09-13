pub fn clamp_percent(current: usize, total: usize) -> u16 {
    if total == 0 {
        return 0;
    }
    ((current.saturating_mul(100) / total).min(100)) as u16
}
