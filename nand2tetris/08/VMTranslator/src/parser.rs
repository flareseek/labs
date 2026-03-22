use std::path::Path;

pub enum CommandType {
    ARITHMETIC,
    PUSH,
    POP,
    LABEL,
    GOTO,
    IF,
    FUNCTION,
    RETURN,
    CALL,
}

pub struct Parser {
    vm_lines: Vec<String>,
    current_line_index: usize,
}

impl Parser {
    // pub fn new(file_path: impl: AsRef<Path>) -> Self
    pub fn new<T: AsRef<Path>>(file_path: T) -> Self {
        let file_path = file_path.as_ref();
        let source_text = std::fs::read_to_string(file_path).expect("failed to read file");
        let vm_lines = source_text
            .lines()
            .map(|line| line.split("//").next().unwrap().trim())
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        Self {
            vm_lines,
            current_line_index: 0,
        }
    }

    pub fn has_more_lines(&self) -> bool {
        self.current_line_index < self.vm_lines.len()
    }

    // Caller must ensure that `has_more_lines()` is true before calling this.
    pub fn advance(&mut self) {
        self.current_line_index += 1;
    }

    pub fn command_type(&self) -> Option<CommandType> {
        let line = &self.vm_lines[self.current_line_index];
        let cmd = line.split(' ').next().unwrap().trim();
        match cmd {
            "push" => Some(CommandType::PUSH),
            "pop" => Some(CommandType::POP),
            "add" | "sub" | "neg" | "eq" | "gt" | "lt" | "and" | "or" | "not" => {
                Some(CommandType::ARITHMETIC)
            }
            "label" => Some(CommandType::LABEL),
            "goto" => Some(CommandType::GOTO),
            "if-goto" => Some(CommandType::IF),
            "function" => Some(CommandType::FUNCTION),
            "return" => Some(CommandType::RETURN),
            "call" => Some(CommandType::CALL),
            _ => None,
        }
    }

    // Caller must ensure that current command type is not `RETURN` before calling this.
    pub fn arg1(&self) -> &str {
        let line = &self.vm_lines[self.current_line_index];
        let mut part = line.split_whitespace();
        let first = part.next().unwrap();
        part.next().unwrap_or(first)
    }

    // Caller must ensure that current command type is only `PUSH`, `POP`, `FUNCTION` or `CALL` before calling this.
    pub fn arg2(&self) -> u16 {
        let line = &self.vm_lines[self.current_line_index];
        line.split_whitespace()
            .nth(2)
            .expect("invalid command type")
            .parse::<u16>()
            .expect("not number")
    }
}
