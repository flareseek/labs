use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

#[derive(Clone, Copy)]
pub enum Segment {
    Constant,
    Argument,
    Local,
    Static,
    This,
    That,
    Pointer,
    Temp,
}

impl Segment {
    fn to_str(&self) -> &str {
        match self {
            Segment::Constant => "constant",
            Segment::Argument => "argument",
            Segment::Local => "local",
            Segment::Static => "static",
            Segment::This => "this",
            Segment::That => "that",
            Segment::Pointer => "pointer",
            Segment::Temp => "temp",
        }
    }
}

pub enum Command {
    Add,
    Sub,
    Neg,
    Eq,
    Gt,
    Lt,
    And,
    Or,
    Not,
}

impl Command {
    fn to_str(&self) -> &str {
        match self {
            Command::Add => "add",
            Command::Sub => "sub",
            Command::Neg => "neg",
            Command::Eq => "eq",
            Command::Gt => "gt",
            Command::Lt => "lt",
            Command::And => "and",
            Command::Or => "or",
            Command::Not => "not",
        }
    }
}

pub struct VMWriter {
    writer: BufWriter<File>,
}

impl VMWriter {
    pub fn new(output_path: impl AsRef<Path>) -> Self {
        let output_path = output_path.as_ref().to_path_buf();
        let output_file_path = if output_path.is_dir() {
            let dir_name = output_path.file_name().unwrap().to_string_lossy();
            output_path.join(format!("{dir_name}.vm"))
        } else {
            output_path.with_extension("vm")
        };

        let file = File::create(output_file_path).expect("failed to create a file");
        let writer = BufWriter::new(file);
        VMWriter { writer }
    }

    pub fn write_push(&mut self, segment: Segment, index: u16) {
        // push segment index (argument, local, static, constant, this, that, pointer, temp)
        let segment = segment.to_str();
        write!(self.writer, "push {segment} {index}\n").unwrap();
    }

    pub fn write_pop(&mut self, segment: Segment, index: u16) {
        // pop segment index (argument, local, static, this, that, pointer, temp)
        let segment = segment.to_str();
        write!(self.writer, "pop {segment} {index}\n").unwrap();
    }

    pub fn write_arithmetic(&mut self, command: Command) {
        /*
         * add | x + y
         * sub | x - y
         * neg | -y
         * eq | x == y
         * gt | x > y
         * lt | x < y
         * and | x And y
         * or | x Or y
         * not | Not y
         */
        write!(self.writer, "{}\n", command.to_str()).unwrap();
    }

    pub fn write_label(&mut self, label: &str) {
        // label label
        write!(self.writer, "label {label}\n").unwrap();
    }

    pub fn write_goto(&mut self, label: &str) {
        // goto label
        write!(self.writer, "goto {label}\n").unwrap();
    }

    pub fn write_if(&mut self, label: &str) {
        // if-goto label
        write!(self.writer, "if-goto {label}\n").unwrap();
    }

    pub fn write_call(&mut self, name: &str, n_args: u16) {
        // call functionName nARgs
        write!(self.writer, "call {name} {n_args}\n").unwrap();
    }

    pub fn write_function(&mut self, name: &str, n_args: u16) {
        // function functionName nVars
        write!(self.writer, "function {name} {n_args}\n").unwrap();
    }

    pub fn write_return(&mut self) {
        // return
        write!(self.writer, "return\n").unwrap();
    }

    pub fn close(&mut self) {
        self.writer.flush().unwrap();
    }
}
