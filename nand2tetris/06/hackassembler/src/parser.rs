use std::io;
use std::path::Path;

pub enum InstructionType {
    AInstruction,
    CInstruction,
    LInstruction,
}

pub struct Parser {
    asm_lines: Vec<String>,
    current_line_index: usize,
}

impl Parser {
    pub fn reset(&mut self) {
        self.current_line_index = 0;
    }

    pub fn current_line_index(&self) -> usize {
        self.current_line_index
    }

    pub fn new(file_path: impl AsRef<Path>) -> io::Result<Self> {
        let file_path = file_path.as_ref();
        let source_text = std::fs::read_to_string(file_path)?;

        let asm_lines = source_text
            .lines()
            .map(|line| line.split("//").next().unwrap().trim())
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();

        Ok(Self {
            asm_lines,
            current_line_index: 0,
        })
    }

    pub fn has_more_lines(&self) -> bool {
        self.current_line_index < self.asm_lines.len()
    }

    /// Caller must ensure that `has_more_lines()` is true before calling this.
    pub fn advance(&mut self) {
        self.current_line_index += 1;
    }

    pub fn instruction_type(&self) -> InstructionType {
        let first_char = self.asm_lines[self.current_line_index]
            .chars()
            .next()
            .unwrap();

        match first_char {
            '@' => InstructionType::AInstruction,
            '(' => InstructionType::LInstruction,
            _ => InstructionType::CInstruction,
        }
    }

    // Caller must ensure that `instruction_type()` returns `InstructionType::AInstruction` `InstructionType::LInstruction` before calling this.
    pub fn symbol(&self) -> &str {
        let instruction_type = self.instruction_type();
        let line = &self.asm_lines[self.current_line_index];

        match instruction_type {
            InstructionType::AInstruction => line.strip_prefix('@').unwrap(),
            InstructionType::LInstruction => &line[1..(line.len() - 1)],
            InstructionType::CInstruction => panic!("symbol() called on C-instruction"),
        }
    }

    // Caller must ensure that `instruction_type()` is `InstructionType::CInstruction` before calling this.
    pub fn dest(&self) -> &str {
        self.asm_lines[self.current_line_index]
            .split_once('=')
            .map_or("", |(dest, _)| dest.trim())
    }

    // Caller must ensure that `instruction_type()` is `InstructionType::CInstruction` before calling this.
    pub fn comp(&self) -> &str {
        self.asm_lines[self.current_line_index]
            .split(';')
            .next()
            .unwrap()
            .trim()
            .rsplit('=')
            .next()
            .unwrap()
            .trim()
    }

    // Caller must ensure that `instruction_type()` is `InstructionType::CInstruction` before calling this.
    pub fn jump(&self) -> &str {
        self.asm_lines[self.current_line_index]
            .split_once(';')
            .map_or("", |(_, jump)| jump.trim())
    }
}
