use std::fs::File;
use std::io::{BufWriter, Write};
use std::panic;
use std::path::Path;

enum CompareNumberType {
    EQ,
    GT,
    LT,
}

impl CompareNumberType {
    fn as_str(&self) -> &'static str {
        match self {
            Self::EQ => "EQ",
            Self::GT => "GT",
            Self::LT => "LT",
        }
    }
}

enum SegmentType {
    LOCAL,
    ARGUMENT,
    THIS,
    THAT,
    TEMP,
    POINTER,
    CONSTANT,
    STATIC,
}

impl SegmentType {
    fn symbol(&self) -> &str {
        match self {
            Self::LOCAL => "LCL",
            Self::ARGUMENT => "ARG",
            Self::THIS => "THIS",
            Self::THAT => "THAT",
            Self::TEMP => "5",
            _ => {
                panic!("the symbol function cannot be used with pointer, constant or static types")
            }
        }
    }
    fn new(segment: &str) -> Self {
        match segment {
            "local" => Self::LOCAL,
            "argument" => Self::ARGUMENT,
            "this" => Self::THIS,
            "that" => Self::THAT,
            "temp" => Self::TEMP,
            "pointer" => Self::POINTER,
            "constant" => Self::CONSTANT,
            "static" => Self::STATIC,
            _ => panic!("invalid segment"),
        }
    }
}

pub struct CodeWriter {
    writer: BufWriter<File>,
    label_index: u16,
    file_name: String,
}

impl CodeWriter {
    pub fn new(output_path: impl AsRef<Path>) -> Self {
        let file_name = output_path
            .as_ref()
            .file_stem()
            .expect("invalid output_path")
            .to_string_lossy()
            .to_string();
        let mut output_path = output_path.as_ref().to_path_buf();
        output_path.set_extension("asm");
        let file = File::create(output_path).expect("failed to create a file");
        CodeWriter {
            writer: BufWriter::new(file),
            label_index: 0,
            file_name,
        }
    }

    fn compare_number_asm(&mut self, number_type: CompareNumberType) -> String {
        let cmd = number_type.as_str();
        let lb = format!("L{}", self.label_index);
        self.label_index += 1;
        format!(
            "//{cmd}\n@SP\nAM=M-1\nD=M\nA=A-1\nD=M-D\nM=-1\n@{lb}\nD;J{cmd}\n@SP\nA=M-1\nM=0\n({lb})\n"
        )
    }

    // Caller must ensure that CommandType is ARITHMETIC before calling this.
    pub fn write_arithmetic(&mut self, cmd: &str) {
        match cmd {
            "add" => {
                write!(
                    self.writer,
                    "// add (x + y)\n@SP\nAM=M-1\nD=M\nA=A-1\nM=D+M\n"
                )
                .expect("command error: add");
            }
            "sub" => {
                write!(
                    self.writer,
                    "// sub (x - y)\n@SP\nAM=M-1\nD=M\nA=A-1\nM=M-D\n"
                )
                .expect("command error: sub");
            }
            "neg" => {
                write!(self.writer, "// neg (-y)\n@SP\nA=M-1\nM=-M\n").expect("command error: neg");
            }
            "eq" => {
                let asm = self.compare_number_asm(CompareNumberType::EQ);
                write!(self.writer, "{}", asm).expect("command error: eq");
            }
            "gt" => {
                let asm = self.compare_number_asm(CompareNumberType::GT);
                write!(self.writer, "{}", asm).expect("command error: gt");
            }
            "lt" => {
                let asm = self.compare_number_asm(CompareNumberType::LT);
                write!(self.writer, "{}", asm).expect("command error: lt");
            }
            "and" => {
                write!(self.writer, "// AND\n@SP\nAM=M-1\nD=M\nA=A-1\nM=D&M\n")
                    .expect("command error: lt");
            }
            "or" => {
                write!(self.writer, "// OR\n@SP\nAM=M-1\nD=M\nA=A-1\nM=D|M\n")
                    .expect("command error: lt");
            }
            "not" => {
                write!(self.writer, "// NOT (!y)\n@SP\nA=M-1\nM=!M\n").expect("command error: neg");
            }
            _ => panic!("invalid command"),
        }
    }

    // Caller must ensure that CommandTypes are PUSH or POP before calling this.
    pub fn write_push_pop(&mut self, cmd: &str, segment: &str, index: u16) {
        let segment_type = SegmentType::new(segment);

        match cmd {
            "push" => {
                match segment_type {
                    SegmentType::LOCAL
                    | SegmentType::ARGUMENT
                    | SegmentType::THIS
                    | SegmentType::THAT => {
                        let symbol = segment_type.symbol();
                        write!(self.writer, "@{index}\nD=A\n@{symbol}\nA=D+M\nD=M\n").unwrap();
                    }
                    SegmentType::TEMP => {
                        let symbol = segment_type.symbol();
                        write!(self.writer, "@{index}\nD=A\n@{symbol}\nA=D+A\nD=M\n").unwrap();
                    }
                    SegmentType::CONSTANT => {
                        write!(self.writer, "@{index}\nD=A\n").unwrap();
                    }
                    SegmentType::POINTER => {
                        let symbol = if index == 0 { "THIS" } else { "THAT" };
                        write!(self.writer, "@{symbol}\nD=M\n").unwrap();
                    }
                    SegmentType::STATIC => {
                        let symbol = format!("{}.{}", self.file_name, index);
                        write!(self.writer, "@{symbol}\nD=M\n").unwrap();
                    }
                }
                write!(self.writer, "@SP\nM=M+1\nA=M-1\nM=D\n").unwrap();
            }
            "pop" => {
                match segment_type {
                    SegmentType::LOCAL
                    | SegmentType::ARGUMENT
                    | SegmentType::THIS
                    | SegmentType::THAT => {
                        let symbol = segment_type.symbol();
                        write!(self.writer, "@{index}\nD=A\n@{symbol}\nD=D+M\n").unwrap();
                    }
                    SegmentType::TEMP => {
                        let symbol = segment_type.symbol();
                        write!(self.writer, "@{index}\nD=A\n@{symbol}\nD=D+A\n").unwrap();
                    }
                    SegmentType::POINTER => {
                        let symbol = if index == 0 { "THIS" } else { "THAT" };
                        write!(self.writer, "@{symbol}\nD=A\n").unwrap();
                    }
                    SegmentType::STATIC => {
                        let symbol = format!("{}.{}", self.file_name, index);
                        write!(self.writer, "@{symbol}\nD=A\n").unwrap();
                    }
                    _ => panic!("invalid segment for pop command"),
                }
                write!(self.writer, "@R13\nM=D\n@SP\nAM=M-1\nD=M\n@R13\nA=M\nM=D\n").unwrap()
            }
            _ => panic!("invalid command"),
        }
    }
    pub fn close(&mut self) {
        write!(self.writer, "(STOP)\n@STOP\n0;JMP\n").unwrap();
        self.writer.flush().unwrap();
    }
}
