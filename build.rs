use std::env;
use std::fs;
use std::path::Path;

fn to_pascal_case(stem: &str) -> String {
    stem.split(['_', '-'])
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icons");

    let icons_dir = Path::new("assets/icons");
    let mut entries: Vec<(String, String)> = Vec::new();

    if let Ok(read_dir) = fs::read_dir(icons_dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("svg")
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            {
                entries.push((stem.to_string(), to_pascal_case(stem)));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut code = String::new();
    code.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n");
    code.push_str("#[repr(usize)]\n");
    code.push_str("pub enum IconKind {\n");
    for (_, variant) in &entries {
        code.push_str(&format!("    {variant},\n"));
    }
    code.push_str("}\n\n");

    code.push_str(&format!("pub const ICON_COUNT: usize = {};\n\n", entries.len()));

    code.push_str("impl IconKind {\n");
    code.push_str("    pub const ALL: &'static [Self] = &[\n");
    for (_, variant) in &entries {
        code.push_str(&format!("        Self::{variant},\n"));
    }
    code.push_str("    ];\n\n");

    code.push_str("    pub fn from_name(name: &str) -> Option<Self> {\n");
    code.push_str("        match name {\n");
    for (stem, variant) in &entries {
        code.push_str(&format!("            \"{stem}\" => Some(Self::{variant}),\n"));
    }
    code.push_str("            _ => None,\n");
    code.push_str("        }\n");
    code.push_str("    }\n\n");

    code.push_str("    pub const fn source(self) -> &'static str {\n");
    code.push_str("        match self {\n");
    for (stem, variant) in &entries {
        code.push_str(&format!(
            "            Self::{variant} => include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/icons/{stem}.svg\")),\n"
        ));
    }
    code.push_str("        }\n");
    code.push_str("    }\n");
    code.push_str("}\n");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    fs::write(Path::new(&out_dir).join("icons_gen.rs"), code).expect("failed to write icons_gen.rs");
}
