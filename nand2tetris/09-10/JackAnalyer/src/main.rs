use std::path::{Path, PathBuf};
mod compilation_engine;
mod jack_tokenizer;

fn main() {
    let file_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("./"));

    let files_path: Vec<PathBuf> = if file_path.is_dir() {
        list_jack_files(&file_path).unwrap()
    } else {
        vec![file_path]
    };

    for path in files_path {
        let tokenizer = jack_tokenizer::JackTokenizer::new(&path);

        let output_path = path
            .parent()
            .unwrap()
            .join("export")
            .join(path.file_stem().unwrap())
            .with_extension(".xml");
        let mut engine = compilation_engine::CompilationEngine::new(tokenizer, &output_path);
        engine.compile_class();
        engine.close();
    }
}

fn list_jack_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if path.extension().and_then(|s| s.to_str()) == Some("jack") {
                files.push(path);
            }
        }
    }

    Ok(files)
}
