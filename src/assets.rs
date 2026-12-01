fn load(dir: &str, day: u8) -> String {
    let path = format!(
        "{}/assets/{dir}/day{day:02}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("cannot read {path}: {err}"))
}

pub fn load_input(day: u8) -> String {
    load("inputs", day)
}

pub fn load_example(day: u8) -> String {
    load("examples", day)
}
