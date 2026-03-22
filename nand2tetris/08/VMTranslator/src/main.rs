mod code_writer;
mod parser;

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let file_path = std::env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().expect("failed to get current directory"));

    let mut code_writer = code_writer::CodeWriter::new(&file_path);

    let files_path: Vec<PathBuf> = if file_path.is_dir() {
        list_vm_files(&file_path).unwrap()
    } else {
        vec![file_path]
    };

    for file_path in files_path {
        let mut parser = parser::Parser::new(&file_path);
        let file_name = file_path
            .file_stem()
            .expect("invalid output_path")
            .to_string_lossy()
            .to_string();
        code_writer.set_file_name(&file_name);

        while parser.has_more_lines() {
            let cmd_type = parser.command_type().expect("invalid command type");

            match cmd_type {
                parser::CommandType::ARITHMETIC => {
                    let cmd = parser.arg1();
                    code_writer.write_arithmetic(cmd);
                }
                parser::CommandType::PUSH | parser::CommandType::POP => {
                    let cmd = if let parser::CommandType::PUSH = cmd_type {
                        "push"
                    } else {
                        "pop"
                    };
                    let segment = parser.arg1();
                    let index = parser.arg2();
                    code_writer.write_push_pop(cmd, segment, index);
                }
                parser::CommandType::IF => {
                    let label = parser.arg1();
                    code_writer.write_if(label);
                }
                parser::CommandType::GOTO => {
                    let label = parser.arg1();
                    code_writer.write_goto(label);
                }
                parser::CommandType::LABEL => {
                    let label = parser.arg1();
                    code_writer.write_label(label);
                }
                parser::CommandType::FUNCTION => {
                    let arg1 = parser.arg1();
                    let arg2 = parser.arg2();
                    code_writer.write_function(arg1, arg2);
                }
                parser::CommandType::RETURN => {
                    code_writer.write_return();
                }
                parser::CommandType::CALL => {
                    let arg1 = parser.arg1();
                    let arg2 = parser.arg2();
                    code_writer.write_call(arg1, arg2);
                }
            }
            parser.advance();
        }
    }
    code_writer.close();
}

fn list_vm_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if path.extension().and_then(|s| s.to_str()) == Some("vm") {
                files.push(path);
            }
        }
    }

    Ok(files)
}
