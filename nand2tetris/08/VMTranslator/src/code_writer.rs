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
    current_file_name: String,
    current_function_name: String,
    current_function_return_index: u16,
}

impl CodeWriter {
    pub fn new(output_path: impl AsRef<Path>) -> Self {
        let output_path = output_path.as_ref().to_path_buf();
        let output_file_path = if output_path.is_dir() {
            let dir_name = output_path.file_name().unwrap().to_string_lossy();
            output_path.join(format!("{dir_name}.asm"))
        } else {
            output_path.with_extension("asm")
        };

        let file = File::create(output_file_path).expect("failed to create a file");
        let mut writer = BufWriter::new(file);

        // Bootstrap
        write!(writer, "@256\nD=A\n@SP\nM=D\n").unwrap();
        let mut instant = CodeWriter {
            writer,
            label_index: 0,
            current_file_name: "".to_string(),
            current_function_name: "".to_string(),
            current_function_return_index: 0,
        };

        instant.write_call("Sys.init", 0);
        instant
    }

    fn get_current_function_label_symbol(&self, label: &str) -> String {
        format!("{}${}", self.current_function_name, label)
    }

    fn get_current_function_return_symbol(&self) -> String {
        format!(
            "{}$ret.{}",
            self.current_function_name, self.current_function_return_index
        )
    }

    pub fn set_file_name(&mut self, filename: &str) {
        self.current_file_name = filename.to_string();
        self.label_index = 0;
    }

    pub fn write_label(&mut self, label: &str) {
        write!(
            self.writer,
            "({})\n",
            self.get_current_function_label_symbol(label)
        )
        .unwrap();
    }

    pub fn write_goto(&mut self, label: &str) {
        write!(
            self.writer,
            "@{}\n0;JMP\n",
            self.get_current_function_label_symbol(label)
        )
        .unwrap();
    }

    pub fn write_return(&mut self) {
        /*
        // Memory Structure
        // | Caller Stack   |
        // | ARG 0          | <-- return value
        // | ARG 1          |
        // | ARG 2          |
        // | Return address | <- return address (the address following the call instruction)
        // | LCL            |
        // | ARG            |
        // | THIS           |
        // | THAT           |
        // | callee local   | <- LCL
         *  frame = LCL
         *  retAddr = *(frame-5)
         *. *ARG = pop()
         *  SP = ARG+1
         *  THAT = *(frame-1)
         *  THIS = *(frame-2)
         *  ARG = *(frame-3)
         *  LCL = *(frame-4)
         *  goto retAddr
         */
        let mut asm: Vec<&str> = Vec::new();

        // frame = LCL
        asm.push("@LCL");
        asm.push("D=M");
        asm.push("@R13");
        asm.push("M=D");

        //  retAddr = *(frame-5)
        asm.push("@5");
        asm.push("A=D-A");
        asm.push("D=M");
        asm.push("@R14");
        asm.push("M=D");

        // *ARG = pop()
        asm.push("@SP");
        asm.push("AM=M-1");
        asm.push("D=M");
        asm.push("@ARG");
        asm.push("A=M");
        asm.push("M=D");

        // SP = ARG + 1
        asm.push("@ARG");
        asm.push("D=M+1");
        asm.push("@SP");
        asm.push("M=D");

        // THAT = *(frame-1)
        asm.push("@R13");
        asm.push("AM=M-1");
        asm.push("D=M");
        asm.push("@THAT");
        asm.push("M=D");

        // THIS = *(frame-2)
        asm.push("@R13");
        asm.push("AM=M-1");
        asm.push("D=M");
        asm.push("@THIS");
        asm.push("M=D");

        // ARG = *(frame-3)
        asm.push("@R13");
        asm.push("AM=M-1");
        asm.push("D=M");
        asm.push("@ARG");
        asm.push("M=D");

        // LCL = *(frame-4)
        asm.push("@R13");
        asm.push("AM=M-1");
        asm.push("D=M");
        asm.push("@LCL");
        asm.push("M=D");

        // goto retAddr
        asm.push("@R14");
        asm.push("A=M");
        asm.push("0;JMP");

        let asm = asm.join("\n");
        write!(self.writer, "{}\n", asm).expect("command error: return");
    }

    pub fn write_if(&mut self, label: &str) {
        /*
         * @SP
         * AM=M-1
         * D=M
         * @label
         * D;JNE // true면 -1, false면 0이므로 0 즉, 같지 않을때 분기
         */
        write!(
            self.writer,
            "@SP\nAM=M-1\nD=M\n@{}\nD;JNE\n",
            self.get_current_function_label_symbol(label)
        )
        .unwrap();
    }

    pub fn write_call(&mut self, function_name: &str, n_args: u16) {
        /*
        // Memory Structure
        // | Caller Stack   |
        // | ARG 0          | <-- return value
        // | ARG 1          |
        // | ARG 2          |
        // | Return address | <- return address (the address following the call instruction)
        // | LCL            |
        // | ARG            |
        // | THIS           |
        // | THAT           |
        // | callee local   | <- LCL

        push returnAddress
        push LCL
        push ARG
        push THIS
        push THAT
        ARG = SP-5-n_args
        LCL=SP
        GOTO function_name
        <-- return Address
        */

        let return_symbol = self.get_current_function_return_symbol();
        let mut asm: Vec<&str> = Vec::new();

        // push returnAddress
        let return_a = format!("@{}", return_symbol.as_str());
        asm.push(return_a.as_str());
        asm.push("D=A");
        asm.push("@SP");
        asm.push("M=M+1");
        asm.push("A=M-1");
        asm.push("M=D");

        //push LCL, ARG, THIS, THAT
        asm.push("@LCL");
        asm.push("D=M");
        asm.push("@SP");
        asm.push("M=M+1");
        asm.push("A=M-1");
        asm.push("M=D");

        asm.push("@ARG");
        asm.push("D=M");
        asm.push("@SP");
        asm.push("M=M+1");
        asm.push("A=M-1");
        asm.push("M=D");

        asm.push("@THIS");
        asm.push("D=M");
        asm.push("@SP");
        asm.push("M=M+1");
        asm.push("A=M-1");
        asm.push("M=D");

        asm.push("@THAT");
        asm.push("D=M");
        asm.push("@SP");
        asm.push("M=M+1");
        asm.push("A=M-1");
        asm.push("M=D");

        // ARG = SP - 5 - n_args
        let args_str = format!("@{}", n_args);
        asm.push("@5");
        asm.push("D=A");
        asm.push(args_str.as_str());
        asm.push("D=D+A");
        asm.push("@SP");
        asm.push("D=M-D");
        asm.push("@ARG");
        asm.push("M=D");

        // LCL=SP
        asm.push("@SP");
        asm.push("D=M");
        asm.push("@LCL");
        asm.push("M=D");

        // GOTO function_name
        let function_a = format!("@{}", function_name);
        asm.push(function_a.as_str());
        asm.push("0;JMP");

        // LABEL
        let return_add = format!("({return_symbol})");
        asm.push(return_add.as_str());

        let asm = asm.join("\n");
        write!(self.writer, "{asm}\n").unwrap();
        self.current_function_return_index += 1;
    }

    pub fn write_function(&mut self, function_name: &str, n_vars: u16) {
        self.current_function_return_index = 0;
        self.current_function_name = function_name.to_string();
        let mut result: Vec<String> = Vec::new();
        result.push(format!("({function_name})"));
        for _ in 0..n_vars {
            result.push("@SP".to_string());
            result.push("M=M+1".to_string());
            result.push("A=M-1".to_string());
            result.push("M=0".to_string());
        }
        let result = result.join("\n");
        write!(self.writer, "{result}\n").expect("command error: function");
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
                        let symbol = format!("{}.{}", self.current_file_name, index);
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
                        let symbol = format!("{}.{}", self.current_file_name, index);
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
