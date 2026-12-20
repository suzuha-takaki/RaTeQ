use std::{env, fs, path::PathBuf};

fn main() {
    const SOURCE: &str = "../../assets/names.toml";
    println!("cargo:rerun-if-changed={SOURCE}");
    let names: toml::Table = fs::read_to_string(SOURCE).unwrap().parse().unwrap();
    let mut code = String::new();
    for key in ["first", "second"] {
        let words: Vec<_> = names[key]
            .as_array()
            .expect("expected a word list")
            .iter()
            .map(|word| word.as_str().expect("expected a string"))
            .collect();
        code.push_str(&format!(
            "const {}: &[&str] = &{:?};\n",
            key.to_uppercase(),
            words
        ));
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("names.rs"), code).unwrap();
}
