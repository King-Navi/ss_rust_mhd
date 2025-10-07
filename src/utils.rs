pub fn parse_bool(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
}

pub fn parse_f64_vec(v: &str) -> Vec<f64> {
    v.split_whitespace()
        .filter_map(|s| s.parse::<f64>().ok())
        .collect()
}

pub fn parse_usize_vec(v: &str) -> Vec<usize> {
    v.split_whitespace()
        .filter_map(|s| s.parse::<usize>().ok())
        .collect()
}