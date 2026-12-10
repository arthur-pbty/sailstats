//! Codes de manche : une place numérique, ou un code (DNF, DNS, OCS, BFD, UFD…).

/// `"3"`, `"(3)"`, `"[3]"`, `"12.0"` → place ; code ou vide → `None`.
pub fn place(code: &str) -> Option<u32> {
    let c = code.trim().trim_matches(|c| matches!(c, '(' | ')' | '[' | ']' | '*')).trim();
    if let Ok(n) = c.parse::<u32>() {
        return (n > 0).then_some(n);
    }
    let f: f64 = c.parse().ok()?;
    (f >= 1.0 && f.fract() == 0.0).then_some(f as u32)
}
