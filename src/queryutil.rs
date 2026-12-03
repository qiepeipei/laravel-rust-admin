pub fn resolve_sort<'a>(
    field: Option<&str>,
    direction: Option<&str>,
    allowed: &[&'a str],
    default_field: &'a str,
    default_desc: bool,
) -> (&'a str, bool) {
    let col = field.map(str::trim).unwrap_or_default();
    let Some(&matched) = allowed.iter().find(|&&item| item == col) else {
        return (default_field, default_desc);
    };

    let desc = match direction.map(|d| d.trim().to_ascii_lowercase()).as_deref() {
        Some("asc") => false,
        Some("desc") => true,
        _ => default_desc,
    };

    (matched, desc)
}

pub fn clamp_per_page(per_page: Option<u64>, default_size: u64, max_size: u64) -> u64 {
    match per_page {
        None | Some(0) => default_size,
        Some(v) if v > max_size => max_size,
        Some(v) => v,
    }
}
