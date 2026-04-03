use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub enum Token {
    Keyword(Keyword),
    Symbol(char),
    Identifier(String),
    IntConst(u16),
    StringConst(String),
}

impl Token {
    pub fn to_xml(&self) -> String {
        match self {
            Token::Identifier(i) => format!("<identifier> {i} </identifier>"),
            Token::IntConst(n) => format!("<integerConstant> {n} </integerConstant>"),
            Token::StringConst(s) => format!("<stringConstant> {s} </stringConstant>"),
            Token::Symbol(s) if *s == '>' => format!("<symbol> &gt; </symbol>"),
            Token::Symbol(s) if *s == '<' => format!("<symbol> &lt; </symbol>"),
            Token::Symbol(s) if *s == '&' => format!("<symbol> &amp; </symbol>"),
            Token::Symbol(s) => format!("<symbol> {s} </symbol>"),
            Token::Keyword(k) => format!("<keyword> {} </keyword>", k.to_str()),
        }
    }
}

pub enum Keyword {
    Class,
    Method,
    Function,
    Constructor,
    Int,
    Boolean,
    Char,
    Void,
    Var,
    Static,
    Field,
    Let,
    Do,
    If,
    Else,
    While,
    Return,
    True,
    False,
    Null,
    This,
}

impl Keyword {
    pub fn to_str(&self) -> &str {
        match self {
            Keyword::Class => "class",
            Keyword::Constructor => "constructor",
            Keyword::Function => "function",
            Keyword::Method => "method",
            Keyword::Field => "field",
            Keyword::Static => "static",
            Keyword::Var => "var",
            Keyword::Int => "int",
            Keyword::Char => "char",
            Keyword::Boolean => "boolean",
            Keyword::Void => "void",
            Keyword::True => "true",
            Keyword::False => "false",
            Keyword::Null => "null",
            Keyword::This => "this",
            Keyword::Let => "let",
            Keyword::Do => "do",
            Keyword::If => "if",
            Keyword::Else => "else",
            Keyword::While => "while",
            Keyword::Return => "return",
        }
    }

    pub fn to_keyword(str: &str) -> Option<Keyword> {
        match str {
            "class" => Some(Keyword::Class),
            "constructor" => Some(Keyword::Constructor),
            "function" => Some(Keyword::Function),
            "method" => Some(Keyword::Method),
            "field" => Some(Keyword::Field),
            "static" => Some(Keyword::Static),
            "var" => Some(Keyword::Var),
            "int" => Some(Keyword::Int),
            "char" => Some(Keyword::Char),
            "boolean" => Some(Keyword::Boolean),
            "void" => Some(Keyword::Void),
            "true" => Some(Keyword::True),
            "false" => Some(Keyword::False),
            "null" => Some(Keyword::Null),
            "this" => Some(Keyword::This),
            "let" => Some(Keyword::Let),
            "do" => Some(Keyword::Do),
            "if" => Some(Keyword::If),
            "else" => Some(Keyword::Else),
            "while" => Some(Keyword::While),
            "return" => Some(Keyword::Return),
            _ => None,
        }
    }
}

pub struct JackTokenizer {
    current_token_index: i32,
    tokens: Vec<Token>,
}

impl JackTokenizer {
    fn is_symbol(symbol: &char) -> bool {
        match symbol {
            '{' | '}' | '(' | ')' | '[' | ']' | '.' | ',' | ';' | '+' | '-' | '*' | '/' | '&'
            | '|' | '<' | '>' | '=' | '~' => true,
            _ => false,
        }
    }

    fn token_parser(str: &str) -> Vec<Token> {
        let mut vec = Vec::<Token>::new();
        let mut chars = str.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    let mut string_const = String::new();
                    while let Some(c2) = chars.next() {
                        match c2 {
                            '"' => break,
                            _ => string_const.push(c2),
                        }
                    }
                    vec.push(Token::StringConst(string_const));
                }
                '/' if chars.peek() == Some(&'*') => {
                    chars.next();
                    while let Some(c2) = chars.next() {
                        if c2 == '*' && chars.peek() == Some(&'/') {
                            chars.next();
                            break;
                        }
                        continue;
                    }
                }
                '/' if chars.peek() == Some(&'/') => {
                    chars.next();
                    while let Some(c2) = chars.next() {
                        if c2 == '\n' {
                            break;
                        }
                    }
                    continue;
                }
                n if n.is_numeric() => {
                    let mut num: u16 = n.to_digit(10).unwrap() as u16;
                    while let Some(&n2) = chars.peek() {
                        if n2.is_numeric() {
                            let n2 = chars.next().unwrap();
                            num *= 10;
                            num += n2.to_digit(10).unwrap() as u16;
                        } else {
                            break;
                        }
                    }
                    vec.push(Token::IntConst(num));
                }
                s if Self::is_symbol(&s) => vec.push(Token::Symbol(s)),
                b if b.is_whitespace() => continue,
                ch => {
                    let mut temp_string = String::from(ch);
                    let mut emitted = false;
                    while let Some(c2) = chars.peek() {
                        match c2 {
                            c if Self::is_symbol(&c) || *c == '"' || c.is_whitespace() => {
                                if let Some(keyword) = Keyword::to_keyword(&temp_string) {
                                    vec.push(Token::Keyword(keyword));
                                } else {
                                    vec.push(Token::Identifier(temp_string.clone()));
                                }
                                emitted = true;
                                break;
                            }
                            _ => {
                                let ch = chars.next().unwrap();
                                temp_string.push(ch);
                            }
                        }
                    }

                    if !emitted {
                        if let Some(keyword) = Keyword::to_keyword(&temp_string) {
                            vec.push(Token::Keyword(keyword));
                        } else {
                            vec.push(Token::Identifier(temp_string));
                        }
                    }
                }
            }
        }
        vec
    }

    fn token_write_string(vec: &Vec<Token>) -> String {
        let mut output = Vec::<String>::new();
        output.push("<tokens>".to_string());
        for token in vec {
            match token {
                Token::Keyword(keyword) => {
                    let keyword_str = keyword.to_str();
                    output.push(format!("<keyword> {keyword_str} </keyword>"));
                }
                Token::Symbol(symbol) => {
                    let symbol = match symbol {
                        '<' => "&lt;",
                        '>' => "&gt;",
                        '&' => "&amp;",
                        _ => &symbol.to_string(),
                    };
                    output.push(format!("<symbol> {symbol} </symbol>"));
                }
                Token::Identifier(identifier) => {
                    output.push(format!("<identifier> {identifier} </identifier>"));
                }
                Token::IntConst(int_const) => {
                    output.push(format!("<integerConstant> {int_const} </integerConstant>"));
                }
                Token::StringConst(string_const) => {
                    output.push(format!("<stringConstant> {string_const} </stringConstant>"));
                }
            }
        }
        output.push("</tokens>\n".to_string());
        output.join("\n")
    }

    fn export_xml(jack_file_path: impl AsRef<Path>, tokens: &Vec<Token>) {
        let jack_file_path = jack_file_path.as_ref();
        let mut parent = jack_file_path.parent().unwrap().to_path_buf();
        let file_name = jack_file_path.file_stem().unwrap().to_string_lossy();
        parent.push("export");
        std::fs::create_dir_all(&parent).expect("Failed to create output directory");
        parent.push(format!("{file_name}T.xml"));
        let file = File::create(parent).expect("Failed to create output file");
        let mut writer = BufWriter::new(file);
        write!(writer, "{}", Self::token_write_string(&tokens))
            .expect("Failed to write to output file");
    }

    pub fn new(jack_file_path: impl AsRef<Path>) -> Self {
        let jack_file_path = jack_file_path.as_ref();
        let jack_file_string =
            std::fs::read_to_string(jack_file_path).expect("Failed to read input file");

        let tokens = Self::token_parser(&jack_file_string);
        Self::export_xml(jack_file_path, &tokens);

        JackTokenizer {
            current_token_index: -1,
            tokens,
        }
    }

    pub fn has_more_tokens(&self) -> bool {
        self.current_token_index + 1 < self.tokens.len() as i32
    }

    // Caller must ensure that `has_more_tokens` is true before calling this.
    pub fn advance(&mut self) {
        self.current_token_index += 1;
    }

    pub fn token_type(&self) -> &Token {
        &self.tokens[self.current_token_index as usize]
    }

    pub fn keyword(&self) -> Option<&Keyword> {
        if let Token::Keyword(keyword) = self.token_type() {
            Some(keyword)
        } else {
            None
        }
    }

    pub fn symbol(&self) -> Option<char> {
        if let Token::Symbol(symbol) = self.token_type() {
            Some(*symbol)
        } else {
            None
        }
    }

    pub fn identifier(&self) -> Option<&str> {
        if let Token::Identifier(identifier) = self.token_type() {
            Some(identifier)
        } else {
            None
        }
    }

    pub fn int_val(&self) -> Option<u16> {
        if let Token::IntConst(int_const) = self.token_type() {
            Some(*int_const)
        } else {
            None
        }
    }

    pub fn string_val(&self) -> Option<&str> {
        if let Token::StringConst(string_const) = self.token_type() {
            Some(string_const)
        } else {
            None
        }
    }
}
