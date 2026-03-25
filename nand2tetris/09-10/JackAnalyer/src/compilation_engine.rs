use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

use crate::jack_tokenizer::{JackTokenizer, Keyword, Token};

pub struct CompilationEngine {
    tokenizer: JackTokenizer,
    writer: BufWriter<File>,
    indent: usize,
}

impl CompilationEngine {
    pub fn new(tokenizer: JackTokenizer, output_file_path: impl AsRef<Path>) -> Self {
        let output_file_path = output_file_path.as_ref();
        let file = File::create(output_file_path).expect("Failed to create output file");
        let writer = BufWriter::new(file);
        CompilationEngine {
            tokenizer,
            writer,
            indent: 0,
        }
    }
    pub fn compile_class(&mut self) {
        self.tokenizer.advance();
        self.depth_begin("<class>");
        let Token::Keyword(_) = self.tokenizer.token_type() else {
            panic!("Expected 'class' keyword at the beginning of a class declaration");
        };

        // 'class'
        self.write_xml_and_token_advance();

        // className
        self.write_xml_and_token_advance();

        // '{'
        self.write_xml_and_token_advance();

        // classVarDec
        loop {
            if let Token::Keyword(Keyword::Static | Keyword::Field) = self.tokenizer.token_type() {
                self.compile_class_var_dec();
            } else {
                break;
            }
        }

        // subroutineDec
        loop {
            if let Token::Keyword(Keyword::Constructor | Keyword::Function | Keyword::Method) =
                self.tokenizer.token_type()
            {
                self.compile_subroutine_dec();
            } else {
                break;
            }
        }

        // '}'
        self.write_xml_and_token_advance();

        self.depth_end("</class>");
    }
    fn compile_class_var_dec(&mut self) {
        self.depth_begin("<classVarDec>");
        loop {
            if let Token::Symbol(';') = self.tokenizer.token_type() {
                break;
            }
            self.write_xml_and_token_advance();
        }
        // ;
        self.write_xml_and_token_advance();
        self.depth_end("</classVarDec>");
    }
    fn compile_subroutine_dec(&mut self) {
        self.depth_begin("<subroutineDec>");

        loop {
            self.write_xml_and_token_advance();
            if let Token::Symbol('(') = self.tokenizer.token_type() {
                // (
                self.write_xml_and_token_advance();
                // params
                self.compile_parameter_list();
                // )
                self.write_xml_and_token_advance();
                break;
            }
        }
        self.compile_subroutine_body();
        self.depth_end("</subroutineDec>");
    }
    fn compile_parameter_list(&mut self) {
        self.depth_begin("<parameterList>");
        loop {
            if let Token::Symbol(')') = self.tokenizer.token_type() {
                break;
            }
            self.write_xml_and_token_advance();
        }
        self.depth_end("</parameterList>");
    }
    fn compile_subroutine_body(&mut self) {
        self.depth_begin("<subroutineBody>");

        // '{'
        self.write_xml_and_token_advance();

        // varDec
        loop {
            if let Token::Keyword(Keyword::Var) = self.tokenizer.token_type() {
                self.compile_var_dec();
            } else {
                break;
            }
        }

        // statements
        self.compile_statements();

        // '}'
        self.write_xml_and_token_advance();

        self.depth_end("</subroutineBody>");
    }
    fn compile_var_dec(&mut self) {
        self.depth_begin("<varDec>");
        loop {
            if let Token::Symbol(';') = self.tokenizer.token_type() {
                break;
            }
            self.write_xml_and_token_advance();
        }
        // ;
        self.write_xml_and_token_advance();
        self.depth_end("</varDec>");
    }
    fn compile_statements(&mut self) {
        self.depth_begin("<statements>");
        loop {
            match self.tokenizer.token_type() {
                Token::Keyword(Keyword::Let) => self.compile_let(),
                Token::Keyword(Keyword::If) => self.compile_if(),
                Token::Keyword(Keyword::While) => self.compile_while(),
                Token::Keyword(Keyword::Do) => self.compile_do(),
                Token::Keyword(Keyword::Return) => self.compile_return(),
                _ => break,
            }
        }
        self.depth_end("</statements>");
    }
    fn compile_let(&mut self) {
        self.depth_begin("<letStatement>");

        // 'let'
        self.write_xml_and_token_advance();

        //varName
        self.write_xml_and_token_advance();

        if let Token::Symbol('[') = self.tokenizer.token_type() {
            // ]
            self.write_xml_and_token_advance();

            self.compile_expression();

            // ]
            self.write_xml_and_token_advance();
        }

        // =
        self.write_xml_and_token_advance();

        // expression
        self.compile_expression();

        // ;
        self.write_xml_and_token_advance();

        self.depth_end("</letStatement>");
    }
    fn compile_if(&mut self) {
        self.depth_begin("<ifStatement>");
        // if
        self.write_xml_and_token_advance();

        // (
        self.write_xml_and_token_advance();

        // expression
        self.compile_expression();

        // )
        self.write_xml_and_token_advance();

        // {
        self.write_xml_and_token_advance();

        // statements
        self.compile_statements();

        // }
        self.write_xml_and_token_advance();

        if let Token::Keyword(Keyword::Else) = self.tokenizer.token_type() {
            // else
            self.write_xml_and_token_advance();

            // {
            self.write_xml_and_token_advance();

            // statements
            self.compile_statements();

            // }
            self.write_xml_and_token_advance();
        }
        self.depth_end("</ifStatement>");
    }
    fn compile_while(&mut self) {
        self.depth_begin("<whileStatement>");

        // while
        self.write_xml_and_token_advance();

        // (
        self.write_xml_and_token_advance();

        // expression
        self.compile_expression();

        // )
        self.write_xml_and_token_advance();

        // {
        self.write_xml_and_token_advance();

        // statements
        self.compile_statements();

        // }
        self.write_xml_and_token_advance();

        self.depth_end("</whileStatement>");
    }
    fn compile_do(&mut self) {
        self.depth_begin("<doStatement>");
        // do
        self.write_xml_and_token_advance();

        // subroutineCall
        // self.compile_expression();
        {
            // name
            self.write_xml_and_token_advance();
            if let Token::Symbol(sym) = self.tokenizer.token_type() {
                self.compile_subroutine_call(*sym);
            }
        }

        // ;
        self.write_xml_and_token_advance();

        self.depth_end("</doStatement>");
    }
    fn compile_return(&mut self) {
        self.depth_begin("<returnStatement>");

        // return
        self.write_xml_and_token_advance();

        // expression
        if !matches!(self.tokenizer.token_type(), Token::Symbol(';')) {
            self.compile_expression();
        }

        // ;
        self.write_xml_and_token_advance();

        self.depth_end("</returnStatement>");
    }
    fn compile_expression(&mut self) {
        self.depth_begin("<expression>");

        // term
        self.compile_term();

        loop {
            if let Token::Symbol(op) = self.tokenizer.token_type() {
                if "+-*/&|<>=".contains(*op) {
                    // op
                    self.write_xml_and_token_advance();

                    // term
                    self.compile_term();

                    continue;
                }
            }
            break;
        }

        self.depth_end("</expression>");
    }
    fn compile_term(&mut self) {
        self.depth_begin("<term>");

        match self.tokenizer.token_type() {
            Token::IntConst(_)
            | Token::StringConst(_)
            | Token::Keyword(Keyword::True | Keyword::False | Keyword::Null | Keyword::This) => {
                self.write_xml_and_token_advance();
            }
            Token::Identifier(_) => {
                // varName | varName[expression] | subroutineCall
                self.write_xml_and_token_advance();

                if let Token::Symbol('[') = self.tokenizer.token_type() {
                    // varName[expression]
                    self.write_xml_and_token_advance();

                    // expression
                    self.compile_expression();

                    // ]
                    self.write_xml_and_token_advance();
                } else if let Token::Symbol(sym) = self.tokenizer.token_type() {
                    // // subroutineCall
                    self.compile_subroutine_call(*sym);
                    // if *sym == '(' {
                    //     // ()
                    //     self.write_xml_and_token_advance();

                    //     self.compile_expression_list();

                    //     // )
                    //     self.write_xml_and_token_advance();
                    // } else if *sym == '.' {
                    //     // .
                    //     self.write_xml_and_token_advance();

                    //     // subroutineName
                    //     self.write_xml_and_token_advance();

                    //     // (
                    //     self.write_xml_and_token_advance();

                    //     // expressionList
                    //     self.compile_expression_list();

                    //     // )
                    //     self.write_xml_and_token_advance();
                    // }
                }
            }
            Token::Symbol('(') => {
                // (
                self.write_xml_and_token_advance();

                // expression
                self.compile_expression();

                // )
                self.write_xml_and_token_advance();
            }
            Token::Symbol(op) if "-~".contains(*op) => {
                // unaryOp term
                self.write_xml_and_token_advance();
                self.compile_term();
            }
            _ => panic!("Unexpected token in term"),
        }

        self.depth_end("</term>");
    }
    fn compile_expression_list(&mut self) -> u16 {
        // (expression (',' expression)*)?
        self.depth_begin("<expressionList>");

        let mut cnt: u16 = 0;
        loop {
            if let Token::Symbol(')') = self.tokenizer.token_type() {
                break;
            }
            if let Token::Symbol(',') = self.tokenizer.token_type() {
                self.write_xml_and_token_advance();
            } else {
                self.compile_expression();
                cnt += 1;
            }
        }
        self.depth_end("</expressionList>");

        cnt
    }

    fn compile_subroutine_call(&mut self, sym: char) {
        if sym == '(' {
            // ()
            self.write_xml_and_token_advance();

            self.compile_expression_list();

            // )
            self.write_xml_and_token_advance();
        } else if sym == '.' {
            // .
            self.write_xml_and_token_advance();

            // subroutineName
            self.write_xml_and_token_advance();

            // (
            self.write_xml_and_token_advance();

            // expressionList
            self.compile_expression_list();

            // )
            self.write_xml_and_token_advance();
        }
    }

    fn write_xml_and_token_advance(&mut self) {
        self.writeln(&self.tokenizer.token_type().to_xml());
        self.tokenizer.advance();
    }

    fn writeln(&mut self, s: &str) {
        write!(self.writer, "{}{}\n", "  ".repeat(self.indent as usize), s).unwrap();
    }

    fn depth_begin(&mut self, s: &str) {
        self.writeln(s);
        self.indent += 1;
    }

    fn depth_end(&mut self, s: &str) {
        self.indent -= 1;
        self.writeln(s);
    }

    pub fn close(&mut self) {
        self.writer.flush().expect("Failed to flush output");
    }
}
