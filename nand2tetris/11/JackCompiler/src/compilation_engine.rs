use std::path::Path;

use crate::{
    jack_tokenizer::{JackTokenizer, Keyword, Token},
    symbol_table::{SymbolKind, SymbolTable},
    vm_writer::{Command, Segment, VMWriter},
};

pub struct CompilationEngine {
    tokenizer: JackTokenizer,
    vm_writer: VMWriter,
    indent: usize,
    class_name: String,
    current_function_name: String,
    if_label_count: u16,
    while_label_count: u16,
    class_symbol_table: SymbolTable,
    current_function_symbol_table: SymbolTable,
}

#[derive(Clone, Copy)]
enum SubroutineKind {
    Constructor,
    Function,
    Method,
}

impl CompilationEngine {
    pub fn new(tokenizer: JackTokenizer, output_file_path: impl AsRef<Path>) -> Self {
        let output_file_path = output_file_path.as_ref();
        let vm_writer = VMWriter::new(output_file_path);
        CompilationEngine {
            tokenizer,
            vm_writer,
            indent: 0,
            class_name: String::new(),
            current_function_name: String::new(),
            if_label_count: 0,
            while_label_count: 0,
            class_symbol_table: SymbolTable::new(),
            current_function_symbol_table: SymbolTable::new(),
        }
    }
    pub fn compile_class(&mut self) {
        self.tokenizer.advance();

        self.class_symbol_table.reset();
        self.if_label_count = 0;
        self.while_label_count = 0;

        // 'class'
        let Token::Keyword(Keyword::Class) = self.tokenizer.token_type() else {
            panic!("Expected 'class' keyword at the beginning of a class declaration");
        };

        self.tokenizer.advance();

        // className
        let Token::Identifier(class_name) = self.tokenizer.token_type() else {
            panic!("Expected class name identifier after 'class' keyword");
        };
        self.class_name = class_name.to_string();
        self.tokenizer.advance();

        // '{'
        self.tokenizer.advance();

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
        self.tokenizer.advance();
    }
    fn compile_class_var_dec(&mut self) {
        // ('static' | 'field') type varName (',' varName)* ';'

        // ('static' | 'field')
        let Token::Keyword(kind) = self.tokenizer.token_type() else {
            panic!(
                "Expected 'static' or 'field' keyword at the beginning of a class variable declaration"
            );
        };
        let kind = match kind {
            Keyword::Static => crate::symbol_table::SymbolKind::Static,
            Keyword::Field => crate::symbol_table::SymbolKind::Field,
            _ => unreachable!(),
        };
        self.tokenizer.advance();

        // type
        let Some(type_str) = self.current_type_name(false) else {
            panic!(
                "Expected type (keyword int, char, boolean or class name identifier) in class variable declaration"
            );
        };
        self.tokenizer.advance();

        // varName
        let Token::Identifier(var1) = self.tokenizer.token_type() else {
            panic!("Expected variable name identifier in class variable declaration");
        };
        self.class_symbol_table.define(var1, &type_str, kind);
        self.tokenizer.advance();

        // (',' varName)*
        while let Token::Symbol(',') = self.tokenizer.token_type() {
            // ','
            self.tokenizer.advance();

            // varName
            let Token::Identifier(var_name) = self.tokenizer.token_type() else {
                panic!("Expected variable name identifier in class variable declaration");
            };
            self.class_symbol_table.define(var_name, &type_str, kind);
            self.tokenizer.advance();
        }

        let Token::Symbol(';') = self.tokenizer.token_type() else {
            panic!("Expected ';' after class variable declaration");
        };
        self.tokenizer.advance();
    }
    fn compile_subroutine_dec(&mut self) {
        // ('constructor' | 'function' | 'method') ('void' | type) subroutineName '(' parameterList ')' subroutineBody

        // ('constructor' | 'function' | 'method')
        let Token::Keyword(category) = self.tokenizer.token_type() else {
            panic!(
                "Expected 'constructor', 'function' or 'method' keyword at the beginning of a subroutine declaration"
            );
        };
        let subroutine_kind = match category {
            Keyword::Constructor => SubroutineKind::Constructor,
            Keyword::Function => SubroutineKind::Function,
            Keyword::Method => SubroutineKind::Method,
            _ => panic!("Expected subroutine keyword"),
        };

        self.current_function_symbol_table.reset();
        self.if_label_count = 0;
        self.while_label_count = 0;

        if matches!(subroutine_kind, SubroutineKind::Method) {
            self.current_function_symbol_table
                .define("this", &self.class_name, SymbolKind::Arg);
        }
        self.tokenizer.advance();

        // ('void' | type)
        if self.current_type_name(true).is_none() {
            panic!(
                "Expected 'void' or type (keyword int, char, boolean or class name identifier) in subroutine declaration"
            );
        }
        self.tokenizer.advance();

        // subroutineName
        let Token::Identifier(subroutine_name) = self.tokenizer.token_type() else {
            panic!("Expected subroutine name identifier in subroutine declaration");
        };
        self.current_function_name = subroutine_name.to_string();
        self.tokenizer.advance();

        // (
        self.tokenizer.advance();

        // params
        self.compile_parameter_list();

        // )
        self.tokenizer.advance();

        self.compile_subroutine_body(subroutine_kind);
    }
    fn compile_parameter_list(&mut self) {
        // ((type varName) (',' type varName)*)?

        loop {
            if let Token::Symbol(')') = self.tokenizer.token_type() {
                break;
            }

            // type
            let Some(type_str) = self.current_type_name(false) else {
                panic!(
                    "Expected type (keyword int, char, boolean or class name identifier) in parameter list"
                );
            };
            self.tokenizer.advance();

            // varName
            let Token::Identifier(var_name) = self.tokenizer.token_type() else {
                panic!("Expected variable name identifier in parameter list");
            };
            self.current_function_symbol_table
                .define(var_name, &type_str, SymbolKind::Arg);
            self.tokenizer.advance();

            // (',' type varName)*
            if let Token::Symbol(',') = self.tokenizer.token_type() {
                self.tokenizer.advance();
            } else {
                break;
            }
        }
    }
    fn compile_subroutine_body(&mut self, subroutine_kind: SubroutineKind) {
        // '{' varDec* statements '}'
        let Token::Symbol('{') = self.tokenizer.token_type() else {
            panic!("Expected '{{' at the start of subroutine body");
        };
        self.tokenizer.advance();

        // varDec*
        loop {
            if let Token::Keyword(Keyword::Var) = self.tokenizer.token_type() {
                self.compile_var_dec();
            } else {
                break;
            }
        }

        self.vm_writer.write_function(
            &self.get_label_from_class_and_subroutine(),
            self.current_function_symbol_table
                .var_count(SymbolKind::Var),
        );

        match subroutine_kind {
            SubroutineKind::Constructor => {
                self.vm_writer.write_push(
                    Segment::Constant,
                    self.class_symbol_table.var_count(SymbolKind::Field),
                );
                self.vm_writer.write_call("Memory.alloc", 1);
                self.vm_writer.write_pop(Segment::Pointer, 0);
            }
            SubroutineKind::Method => {
                self.vm_writer.write_push(Segment::Argument, 0);
                self.vm_writer.write_pop(Segment::Pointer, 0);
            }
            SubroutineKind::Function => {}
        }

        // statements
        self.compile_statements();

        // '}'
        let Token::Symbol('}') = self.tokenizer.token_type() else {
            panic!("Expected '}}' at the end of subroutine body");
        };
        self.tokenizer.advance();
    }
    fn compile_var_dec(&mut self) {
        // 'var' type varName (',' varName)* ';'

        // 'var'
        self.tokenizer.advance();

        // type
        let Some(type_str) = self.current_type_name(false) else {
            panic!(
                "Expected type (keyword int, char, boolean or class name identifier) in variable declaration"
            );
        };
        self.tokenizer.advance();

        // varName
        let Token::Identifier(var1) = self.tokenizer.token_type() else {
            panic!("Expected variable name identifier in variable declaration");
        };
        self.current_function_symbol_table
            .define(var1, &type_str, SymbolKind::Var);
        self.tokenizer.advance();

        // (',' varName)*
        while let Token::Symbol(',') = self.tokenizer.token_type() {
            // ','
            self.tokenizer.advance();

            // varName
            let Token::Identifier(var_name) = self.tokenizer.token_type() else {
                panic!("Expected variable name identifier in variable declaration");
            };
            self.current_function_symbol_table
                .define(var_name, &type_str, SymbolKind::Var);
            self.tokenizer.advance();
        }

        let Token::Symbol(';') = self.tokenizer.token_type() else {
            panic!("Expected ';' after variable declaration");
        };
        self.tokenizer.advance();
    }
    fn compile_statements(&mut self) {
        // statement*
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
    }
    fn compile_let(&mut self) {
        // 'let' varName ('[' expression ']')? '=' expression ';'

        // let
        self.tokenizer.advance();

        // varName
        let Token::Identifier(var_name) = self.tokenizer.token_type() else {
            panic!("Expected variable name identifier in let statement");
        };
        let index = if self
            .current_function_symbol_table
            .kind_of(var_name)
            .is_some()
        {
            self.current_function_symbol_table.index_of(var_name)
        } else {
            self.class_symbol_table.index_of(var_name)
        };
        let seg = self
            .current_function_symbol_table
            .kind_of(var_name)
            .or_else(|| self.class_symbol_table.kind_of(var_name))
            .expect("Undefined variable name in let statement");

        let seg = match seg {
            SymbolKind::Static => Segment::Static,
            SymbolKind::Field => Segment::This,
            SymbolKind::Arg => Segment::Argument,
            SymbolKind::Var => Segment::Local,
        };
        self.tokenizer.advance();

        let mut is_array = false;
        if let Token::Symbol('[') = self.tokenizer.token_type() {
            // [
            self.tokenizer.advance();

            // expression
            self.compile_expression();

            // ]
            self.tokenizer.advance();

            self.vm_writer.write_push(seg, index);
            self.vm_writer.write_arithmetic(Command::Add);

            is_array = true;
        }

        // =
        self.tokenizer.advance();

        // expression
        self.compile_expression();

        // ;
        if is_array {
            self.vm_writer.write_pop(Segment::Temp, 0);
            self.vm_writer.write_pop(Segment::Pointer, 1);
            self.vm_writer.write_push(Segment::Temp, 0);
            self.vm_writer.write_pop(Segment::That, 0);
        } else {
            self.vm_writer.write_pop(seg, index);
        }
        self.tokenizer.advance();
    }
    fn compile_if(&mut self) {
        // 'if' '(' expression ')' '{' statements '}' ('else' '{' statements '}')?

        // if
        self.tokenizer.advance();

        // (
        self.tokenizer.advance();

        let (if_true_label, if_false_label, if_end_label) = self.next_if_labels();

        // expression
        self.compile_expression();

        // )
        self.tokenizer.advance();

        /*
         * if-goto {true_label}
         * goto {false_label}
         * label {true_label}
         * ... code ...
         * goto {end_label}
         * label {false_label}
         * ... code ...
         * label {end_label}
         */
        self.vm_writer.write_if(&if_true_label);
        self.vm_writer.write_goto(&if_false_label);
        self.vm_writer.write_label(&if_true_label);

        // {
        self.tokenizer.advance();

        // statements
        self.compile_statements();

        // }
        self.tokenizer.advance();

        if matches!(self.tokenizer.token_type(), Token::Keyword(Keyword::Else)) {
            self.vm_writer.write_goto(&if_end_label);
            self.vm_writer.write_label(&if_false_label);

            // else
            self.tokenizer.advance();

            // {
            self.tokenizer.advance();

            // statements
            self.compile_statements();

            // }
            self.tokenizer.advance();

            self.vm_writer.write_label(&if_end_label);
        } else {
            self.vm_writer.write_label(&if_false_label);
        }
    }
    fn compile_while(&mut self) {
        // 'while' '(' expression ')' '{' statements '}'
        let (while_exp_label, while_end_label) = self.next_while_labels();
        self.vm_writer.write_label(&while_exp_label);

        // while
        self.tokenizer.advance();

        // (
        self.tokenizer.advance();

        // expression
        self.compile_expression();

        // )
        self.tokenizer.advance();

        // if not condition => end
        self.vm_writer.write_arithmetic(Command::Not);
        self.vm_writer.write_if(&while_end_label);

        // {
        self.tokenizer.advance();

        // statements
        self.compile_statements();

        // }
        self.tokenizer.advance();

        self.vm_writer.write_goto(&while_exp_label);
        self.vm_writer.write_label(&while_end_label);
    }
    fn compile_do(&mut self) {
        // 'do' subroutineCall ';'
        self.tokenizer.advance();

        let Token::Identifier(name) = self.tokenizer.token_type() else {
            panic!("Expected subroutine, class, or variable name identifier in do statement");
        };
        let base_name = name.to_string();
        self.tokenizer.advance();

        let mut n_args = 0;
        let call_name = match self.tokenizer.token_type() {
            Token::Symbol('(') => {
                self.vm_writer.write_push(Segment::Pointer, 0);
                n_args += 1;

                self.tokenizer.advance();
                n_args += self.compile_expression_list();

                let Token::Symbol(')') = self.tokenizer.token_type() else {
                    panic!("Expected ')' after argument list in do statement");
                };
                self.tokenizer.advance();

                format!("{}.{}", self.class_name, base_name)
            }
            Token::Symbol('.') => {
                self.tokenizer.advance();

                let Token::Identifier(subroutine_name) = self.tokenizer.token_type() else {
                    panic!("Expected subroutine name after '.' in do statement");
                };
                let subroutine_name = subroutine_name.to_string();

                let call_name = if let Some(kind) = self
                    .current_function_symbol_table
                    .kind_of(&base_name)
                    .or_else(|| self.class_symbol_table.kind_of(&base_name))
                {
                    let (segment, index, type_name) = if self
                        .current_function_symbol_table
                        .kind_of(&base_name)
                        .is_some()
                    {
                        (
                            match kind {
                                SymbolKind::Static => Segment::Static,
                                SymbolKind::Field => Segment::This,
                                SymbolKind::Arg => Segment::Argument,
                                SymbolKind::Var => Segment::Local,
                            },
                            self.current_function_symbol_table.index_of(&base_name),
                            self.current_function_symbol_table
                                .type_of(&base_name)
                                .to_string(),
                        )
                    } else {
                        (
                            match kind {
                                SymbolKind::Static => Segment::Static,
                                SymbolKind::Field => Segment::This,
                                SymbolKind::Arg => Segment::Argument,
                                SymbolKind::Var => Segment::Local,
                            },
                            self.class_symbol_table.index_of(&base_name),
                            self.class_symbol_table.type_of(&base_name).to_string(),
                        )
                    };

                    self.vm_writer.write_push(segment, index);
                    n_args += 1;
                    format!("{type_name}.{subroutine_name}")
                } else {
                    format!("{base_name}.{subroutine_name}")
                };

                self.tokenizer.advance();

                let Token::Symbol('(') = self.tokenizer.token_type() else {
                    panic!("Expected '(' after subroutine name in do statement");
                };
                self.tokenizer.advance();

                n_args += self.compile_expression_list();

                let Token::Symbol(')') = self.tokenizer.token_type() else {
                    panic!("Expected ')' after argument list in do statement");
                };
                self.tokenizer.advance();

                call_name
            }
            _ => panic!("Expected '(' or '.' after identifier in do statement"),
        };

        self.vm_writer.write_call(&call_name, n_args);
        self.vm_writer.write_pop(Segment::Temp, 0);

        let Token::Symbol(';') = self.tokenizer.token_type() else {
            panic!("Expected ';' at the end of do statement");
        };
        self.tokenizer.advance();
    }
    fn compile_return(&mut self) {
        // 'return'
        let Token::Keyword(Keyword::Return) = self.tokenizer.token_type() else {
            panic!("Expected 'return' keyword at the beginning of a return statement");
        };
        self.tokenizer.advance();

        // expression?
        if matches!(self.tokenizer.token_type(), Token::Symbol(';')) {
            // Jack void returns still need a value on the VM stack.
            self.vm_writer.write_push(Segment::Constant, 0);
        } else {
            self.compile_expression();
        }

        // ';'
        let Token::Symbol(';') = self.tokenizer.token_type() else {
            panic!("Expected ';' at the end of a return statement");
        };
        self.tokenizer.advance();

        self.vm_writer.write_return();
    }
    fn compile_expression(&mut self) {
        self.compile_term();

        loop {
            let op = match self.tokenizer.token_type() {
                Token::Symbol(op) if "+-*/&|<>=".contains(*op) => *op,
                _ => break,
            };

            self.tokenizer.advance();
            self.compile_term();

            match op {
                '+' => self.vm_writer.write_arithmetic(Command::Add),
                '-' => self.vm_writer.write_arithmetic(Command::Sub),
                '*' => self.vm_writer.write_call("Math.multiply", 2),
                '/' => self.vm_writer.write_call("Math.divide", 2),
                '&' => self.vm_writer.write_arithmetic(Command::And),
                '|' => self.vm_writer.write_arithmetic(Command::Or),
                '<' => self.vm_writer.write_arithmetic(Command::Lt),
                '>' => self.vm_writer.write_arithmetic(Command::Gt),
                '=' => self.vm_writer.write_arithmetic(Command::Eq),
                _ => unreachable!(),
            }
        }
    }
    fn compile_term(&mut self) {
        match self.tokenizer.token_type() {
            Token::IntConst(value) => {
                self.vm_writer.write_push(Segment::Constant, *value);
                self.tokenizer.advance();
            }
            Token::StringConst(value) => {
                let value = value.clone();
                self.vm_writer
                    .write_push(Segment::Constant, value.chars().count() as u16);
                self.vm_writer.write_call("String.new", 1);
                for ch in value.chars() {
                    self.vm_writer.write_push(Segment::Constant, ch as u16);
                    self.vm_writer.write_call("String.appendChar", 2);
                }
                self.tokenizer.advance();
            }
            Token::Keyword(Keyword::True) => {
                self.vm_writer.write_push(Segment::Constant, 0);
                self.vm_writer.write_arithmetic(Command::Not);
                self.tokenizer.advance();
            }
            Token::Keyword(Keyword::False | Keyword::Null) => {
                self.vm_writer.write_push(Segment::Constant, 0);
                self.tokenizer.advance();
            }
            Token::Keyword(Keyword::This) => {
                self.vm_writer.write_push(Segment::Pointer, 0);
                self.tokenizer.advance();
            }
            Token::Identifier(name) => {
                let name = name.to_string();
                self.tokenizer.advance();

                match self.tokenizer.token_type() {
                    Token::Symbol('[') => {
                        let (segment, index, _) = self
                            .resolve_symbol(&name)
                            .unwrap_or_else(|| panic!("Undefined array variable '{name}'"));

                        self.vm_writer.write_push(segment, index);
                        self.tokenizer.advance();
                        self.compile_expression();

                        let Token::Symbol(']') = self.tokenizer.token_type() else {
                            panic!("Expected ']' after array index expression");
                        };
                        self.tokenizer.advance();

                        self.vm_writer.write_arithmetic(Command::Add);
                        self.vm_writer.write_pop(Segment::Pointer, 1);
                        self.vm_writer.write_push(Segment::That, 0);
                    }
                    Token::Symbol('(') | Token::Symbol('.') => {
                        let mut n_args = 0;
                        let call_name = match self.tokenizer.token_type() {
                            Token::Symbol('(') => {
                                self.vm_writer.write_push(Segment::Pointer, 0);
                                n_args += 1;

                                self.tokenizer.advance();
                                n_args += self.compile_expression_list();

                                let Token::Symbol(')') = self.tokenizer.token_type() else {
                                    panic!("Expected ')' after argument list");
                                };
                                self.tokenizer.advance();

                                format!("{}.{}", self.class_name, name)
                            }
                            Token::Symbol('.') => {
                                self.tokenizer.advance();

                                let Token::Identifier(subroutine_name) =
                                    self.tokenizer.token_type()
                                else {
                                    panic!("Expected subroutine name after '.'");
                                };
                                let subroutine_name = subroutine_name.to_string();
                                self.tokenizer.advance();

                                let call_name = if let Some((segment, index, type_name)) =
                                    self.resolve_symbol(&name)
                                {
                                    self.vm_writer.write_push(segment, index);
                                    n_args += 1;
                                    format!("{type_name}.{subroutine_name}")
                                } else {
                                    format!("{name}.{subroutine_name}")
                                };

                                let Token::Symbol('(') = self.tokenizer.token_type() else {
                                    panic!("Expected '(' after subroutine name");
                                };
                                self.tokenizer.advance();

                                n_args += self.compile_expression_list();

                                let Token::Symbol(')') = self.tokenizer.token_type() else {
                                    panic!("Expected ')' after argument list");
                                };
                                self.tokenizer.advance();

                                call_name
                            }
                            _ => unreachable!(),
                        };

                        self.vm_writer.write_call(&call_name, n_args);
                    }
                    _ => {
                        let (segment, index, _) = self
                            .resolve_symbol(&name)
                            .unwrap_or_else(|| panic!("Undefined variable '{name}'"));
                        self.vm_writer.write_push(segment, index);
                    }
                }
            }
            Token::Symbol('(') => {
                self.tokenizer.advance();
                self.compile_expression();

                let Token::Symbol(')') = self.tokenizer.token_type() else {
                    panic!("Expected ')' after parenthesized expression");
                };
                self.tokenizer.advance();
            }
            Token::Symbol(op @ ('-' | '~')) => {
                let op = *op;
                self.tokenizer.advance();
                self.compile_term();

                match op {
                    '-' => self.vm_writer.write_arithmetic(Command::Neg),
                    '~' => self.vm_writer.write_arithmetic(Command::Not),
                    _ => unreachable!(),
                }
            }
            _ => panic!("Unexpected token in term"),
        }
    }
    fn compile_expression_list(&mut self) -> u16 {
        let mut count = 0;

        loop {
            if matches!(self.tokenizer.token_type(), Token::Symbol(')')) {
                break;
            }

            if matches!(self.tokenizer.token_type(), Token::Symbol(',')) {
                self.tokenizer.advance();
                continue;
            }

            self.compile_expression();
            count += 1;
        }

        count
    }

    fn write_xml_and_token_advance(&mut self) {
        self.writeln(&self.tokenizer.token_type().to_xml());
        self.tokenizer.advance();
    }

    fn writeln(&mut self, s: &str) {
        // write!(self.writer, "{}{}\n", "  ".repeat(self.indent as usize), s).unwrap();
    }

    fn depth_begin(&mut self, s: &str) {
        self.writeln(s);
        self.indent += 1;
    }

    fn depth_end(&mut self, s: &str) {
        self.indent -= 1;
        self.writeln(s);
    }

    fn get_label_from_class_and_subroutine(&self) -> String {
        format!("{}.{}", self.class_name, self.current_function_name)
    }

    fn resolve_symbol(&self, name: &str) -> Option<(Segment, u16, String)> {
        if let Some(kind) = self.current_function_symbol_table.kind_of(name).copied() {
            Some((
                Self::segment_from_symbol_kind(kind),
                self.current_function_symbol_table.index_of(name),
                self.current_function_symbol_table.type_of(name).to_string(),
            ))
        } else {
            self.class_symbol_table.kind_of(name).copied().map(|kind| {
                (
                    Self::segment_from_symbol_kind(kind),
                    self.class_symbol_table.index_of(name),
                    self.class_symbol_table.type_of(name).to_string(),
                )
            })
        }
    }

    fn segment_from_symbol_kind(kind: SymbolKind) -> Segment {
        match kind {
            SymbolKind::Static => Segment::Static,
            SymbolKind::Field => Segment::This,
            SymbolKind::Arg => Segment::Argument,
            SymbolKind::Var => Segment::Local,
        }
    }

    fn next_if_labels(&mut self) -> (String, String, String) {
        let idx = self.if_label_count;
        self.if_label_count += 1;
        let base = self.get_label_from_class_and_subroutine();
        (
            format!("{base}$IF_TRUE{idx}"),
            format!("{base}$IF_FALSE{idx}"),
            format!("{base}$IF_END{idx}"),
        )
    }

    fn next_while_labels(&mut self) -> (String, String) {
        let idx = self.while_label_count;
        self.while_label_count += 1;
        let base = self.get_label_from_class_and_subroutine();
        (
            format!("{base}$WHILE_EXP{idx}"),
            format!("{base}$WHILE_END{idx}"),
        )
    }

    fn current_type_name(&self, allow_void: bool) -> Option<String> {
        match self.tokenizer.token_type() {
            Token::Keyword(keyword) => match keyword {
                Keyword::Int | Keyword::Char | Keyword::Boolean => {
                    Some(keyword.to_str().to_string())
                }
                Keyword::Void if allow_void => Some(keyword.to_str().to_string()),
                _ => None,
            },
            Token::Identifier(type_name) => Some(type_name.to_string()),
            _ => None,
        }
    }

    pub fn close(&mut self) {
        self.vm_writer.close();
    }
}
