mod code_writer;
mod parser;

fn main() {
    let file_path = std::env::args()
        .nth(1)
        .expect("input file path is required");
    let mut parser = parser::Parser::new(&file_path);
    let mut code_writer = code_writer::CodeWriter::new(&file_path);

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
            _ => {
                unimplemented!()
            }
        }
        parser.advance();
    }
    code_writer.close();
}
