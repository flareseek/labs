use std::error::Error;
use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandType {
    ACommand,
    CCommand,
    LCommand,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    line: Option<usize>,
    message: String,
}

impl ParseError {
    fn new(line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }

    pub fn line(&self) -> Option<usize> {
        self.line
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {}: {}", line, self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl Error for ParseError {}

#[derive(Debug, Clone)]
struct SourceCommand {
    text: String,
    source_line: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Parser {
    commands: Vec<SourceCommand>,
    current_index: Option<usize>,
}

impl Parser {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, ParseError> {
        let source =
            std::fs::read_to_string(path).map_err(|err| ParseError::new(None, err.to_string()))?;
        Ok(Self::from_source(&source))
    }

    pub fn from_source(source: &str) -> Self {
        let commands = source
            .lines()
            .enumerate()
            .filter_map(|(idx, raw_line)| {
                let normalized = strip_comments_and_trim(raw_line)?;
                Some(SourceCommand {
                    text: normalized,
                    source_line: idx + 1,
                })
            })
            .collect();

        Self {
            commands,
            current_index: None,
        }
    }

    pub fn has_more_commands(&self) -> bool {
        let next_index = self.current_index.map_or(0, |idx| idx + 1);
        next_index < self.commands.len()
    }

    pub fn advance(&mut self) -> Result<(), ParseError> {
        let next_index = self.current_index.map_or(0, |idx| idx + 1);
        if next_index >= self.commands.len() {
            return Err(ParseError::new(None, "no more commands to advance"));
        }

        self.current_index = Some(next_index);
        Ok(())
    }

    pub fn command_type(&self) -> Result<CommandType, ParseError> {
        let command = self.current_command()?;
        let ty = match command.text.chars().next() {
            Some('@') => CommandType::ACommand,
            Some('(') => CommandType::LCommand,
            Some(_) => CommandType::CCommand,
            None => return Err(ParseError::new(Some(command.source_line), "empty command")),
        };
        Ok(ty)
    }

    pub fn symbol(&self) -> Result<&str, ParseError> {
        let command = self.current_command()?;
        match self.command_type()? {
            CommandType::ACommand => {
                let symbol = command.text.trim_start_matches('@').trim();
                if symbol.is_empty() {
                    return Err(ParseError::new(
                        Some(command.source_line),
                        "A-command requires a symbol after '@'",
                    ));
                }
                Ok(symbol)
            }
            CommandType::LCommand => {
                let text = command.text.trim();
                if !(text.starts_with('(') && text.ends_with(')')) {
                    return Err(ParseError::new(
                        Some(command.source_line),
                        "L-command must be wrapped with parentheses, like '(LOOP)'",
                    ));
                }

                let symbol = &text[1..text.len() - 1];
                if symbol.trim().is_empty() {
                    return Err(ParseError::new(
                        Some(command.source_line),
                        "L-command label cannot be empty",
                    ));
                }
                Ok(symbol.trim())
            }
            CommandType::CCommand => Err(ParseError::new(
                Some(command.source_line),
                "symbol() is valid only for A- or L-command",
            )),
        }
    }

    pub fn dest(&self) -> Result<Option<&str>, ParseError> {
        let command = self.current_command()?;
        self.ensure_c_command(command)?;
        let (dest, _, _) = parse_c_parts(&command.text).map_err(|msg| {
            ParseError::new(
                Some(command.source_line),
                format!("invalid C-command '{}': {}", command.text, msg),
            )
        })?;
        Ok(dest)
    }

    pub fn comp(&self) -> Result<&str, ParseError> {
        let command = self.current_command()?;
        self.ensure_c_command(command)?;
        let (_, comp, _) = parse_c_parts(&command.text).map_err(|msg| {
            ParseError::new(
                Some(command.source_line),
                format!("invalid C-command '{}': {}", command.text, msg),
            )
        })?;
        Ok(comp)
    }

    pub fn jump(&self) -> Result<Option<&str>, ParseError> {
        let command = self.current_command()?;
        self.ensure_c_command(command)?;
        let (_, _, jump) = parse_c_parts(&command.text).map_err(|msg| {
            ParseError::new(
                Some(command.source_line),
                format!("invalid C-command '{}': {}", command.text, msg),
            )
        })?;
        Ok(jump)
    }

    pub fn reset(&mut self) {
        self.current_index = None;
    }

    pub fn current_line_number(&self) -> Option<usize> {
        self.current_index.map(|idx| self.commands[idx].source_line)
    }

    fn current_command(&self) -> Result<&SourceCommand, ParseError> {
        self.current_index
            .and_then(|idx| self.commands.get(idx))
            .ok_or_else(|| ParseError::new(None, "call advance() before reading command fields"))
    }

    fn ensure_c_command(&self, command: &SourceCommand) -> Result<(), ParseError> {
        if self.command_type()? != CommandType::CCommand {
            return Err(ParseError::new(
                Some(command.source_line),
                "dest/comp/jump are valid only for C-command",
            ));
        }
        Ok(())
    }
}

fn strip_comments_and_trim(line: &str) -> Option<String> {
    let without_comment = line.split("//").next().unwrap_or_default().trim();
    if without_comment.is_empty() {
        None
    } else {
        Some(without_comment.to_string())
    }
}

fn parse_c_parts(command: &str) -> Result<(Option<&str>, &str, Option<&str>), &'static str> {
    let (dest, comp_jump) = match command.split_once('=') {
        Some((dest, rest)) => {
            if rest.contains('=') {
                return Err("contains more than one '='");
            }
            let dest = dest.trim();
            if dest.is_empty() {
                return Err("destination is empty");
            }
            (Some(dest), rest.trim())
        }
        None => (None, command.trim()),
    };

    let (comp, jump) = match comp_jump.split_once(';') {
        Some((comp, jump)) => {
            if jump.contains(';') {
                return Err("contains more than one ';'");
            }
            let comp = comp.trim();
            let jump = jump.trim();
            if comp.is_empty() {
                return Err("computation part is empty");
            }
            if jump.is_empty() {
                return Err("jump part is empty");
            }
            (comp, Some(jump))
        }
        None => {
            let comp = comp_jump.trim();
            if comp.is_empty() {
                return Err("computation part is empty");
            }
            (comp, None)
        }
    };

    Ok((dest, comp, jump))
}

#[cfg(test)]
mod tests {
    use super::{CommandType, Parser};

    #[test]
    fn strips_comments_and_blank_lines() {
        let source = r#"
            // bootstrap
            @2   // load 2
            D=A

            (LOOP)
            0;JMP // end
        "#;
        let mut parser = Parser::from_source(source);

        assert!(parser.has_more_commands());
        parser.advance().unwrap();
        assert_eq!(parser.command_type().unwrap(), CommandType::ACommand);
        assert_eq!(parser.symbol().unwrap(), "2");

        parser.advance().unwrap();
        assert_eq!(parser.command_type().unwrap(), CommandType::CCommand);
        assert_eq!(parser.dest().unwrap(), Some("D"));
        assert_eq!(parser.comp().unwrap(), "A");
        assert_eq!(parser.jump().unwrap(), None);

        parser.advance().unwrap();
        assert_eq!(parser.command_type().unwrap(), CommandType::LCommand);
        assert_eq!(parser.symbol().unwrap(), "LOOP");

        parser.advance().unwrap();
        assert_eq!(parser.command_type().unwrap(), CommandType::CCommand);
        assert_eq!(parser.dest().unwrap(), None);
        assert_eq!(parser.comp().unwrap(), "0");
        assert_eq!(parser.jump().unwrap(), Some("JMP"));

        assert!(!parser.has_more_commands());
    }

    #[test]
    fn reports_error_on_wrong_accessor() {
        let source = "@value";
        let mut parser = Parser::from_source(source);
        parser.advance().unwrap();
        let err = parser.comp().unwrap_err();
        assert!(err.message().contains("valid only for C-command"));
    }

    #[test]
    fn detects_invalid_l_command() {
        let source = "(BROKEN";
        let mut parser = Parser::from_source(source);
        parser.advance().unwrap();
        let err = parser.symbol().unwrap_err();
        assert!(err.message().contains("wrapped with parentheses"));
    }

    #[test]
    fn parses_comp_dest_jump_variants() {
        let source = r#"
            D=M+1;JGT
            AM=D-1
            D|M;JNE
        "#;
        let mut parser = Parser::from_source(source);

        parser.advance().unwrap();
        assert_eq!(parser.dest().unwrap(), Some("D"));
        assert_eq!(parser.comp().unwrap(), "M+1");
        assert_eq!(parser.jump().unwrap(), Some("JGT"));

        parser.advance().unwrap();
        assert_eq!(parser.dest().unwrap(), Some("AM"));
        assert_eq!(parser.comp().unwrap(), "D-1");
        assert_eq!(parser.jump().unwrap(), None);

        parser.advance().unwrap();
        assert_eq!(parser.dest().unwrap(), None);
        assert_eq!(parser.comp().unwrap(), "D|M");
        assert_eq!(parser.jump().unwrap(), Some("JNE"));
    }
}
