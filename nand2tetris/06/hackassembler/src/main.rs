mod code;
mod parser;
mod symbol_table;

use code::Code;
use std::path::PathBuf;

fn main() {
    let file_path = std::env::args().nth(1).expect("파일 경로를 입력해주세요.");
    let mut parser = parser::Parser::new(file_path.as_str()).expect("파일을 찾을 수 없습니다.");
    let mut binary_lines: Vec<String> = Vec::new();

    while parser.has_more_lines() {
        let instruction_type = parser.instruction_type();
        match instruction_type {
            parser::InstructionType::AInstruction => {
                let symbol = parser.symbol();
                let n: u16 = symbol.parse().expect("숫자가 아닙니다.");
                binary_lines.push(format!("0{:015b}", n));
            }
            parser::InstructionType::CInstruction => {
                let dest_str = parser.dest();
                let comp_str = parser.comp();
                let jump_str = parser.jump();

                println!("dest: {}, comp: {}, jump: {}", dest_str, comp_str, jump_str);

                let dest = Code::dest(dest_str);
                let comp = Code::comp(comp_str);
                let jump = Code::jump(jump_str);

                binary_lines.push(format!("111{}{}{}", comp, dest, jump));
            }
            parser::InstructionType::LInstruction => {
                todo!()
            }
        }
        parser.advance();
    }

    let binary = binary_lines.join("\n");
    let mut output_path = PathBuf::from(file_path);
    output_path.set_extension("hack");
    std::fs::write(output_path.to_string_lossy().into_owned(), binary)
        .expect("출력을 저장할 수 없습니다.");
}
