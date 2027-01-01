#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Novice,
    Pro,
    All,
}

pub fn parse_mode_from_args() -> Mode {
    let arg = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "novice".to_string())
        .to_lowercase();

    match arg.as_str() {
        "novice" => Mode::Novice,
        "pro" => Mode::Pro,
        "all" | "test" => Mode::All,
        _ => Mode::Novice,
    }
}
