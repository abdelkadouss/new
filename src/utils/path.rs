/// Expands a path to its absolute form NOTE: UNIX implementation
pub fn expand(path: &mut String) {
    if path.starts_with("~") {
        let home = std::env::var("HOME").unwrap();
        *path = path.replace("~", home.as_str());
    }
}
