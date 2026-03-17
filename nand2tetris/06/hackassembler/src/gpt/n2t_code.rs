use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeError {
    InvalidDest(String),
    InvalidComp(String),
    InvalidJump(String),
}

impl fmt::Display for CodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDest(mnemonic) => write!(f, "invalid dest mnemonic: '{mnemonic}'"),
            Self::InvalidComp(mnemonic) => write!(f, "invalid comp mnemonic: '{mnemonic}'"),
            Self::InvalidJump(mnemonic) => write!(f, "invalid jump mnemonic: '{mnemonic}'"),
        }
    }
}

impl Error for CodeError {}

impl Code {
    pub fn dest(mnemonic: Option<&str>) -> Result<&'static str, CodeError> {
        let mnemonic = mnemonic.unwrap_or("").trim();
        let bits = match mnemonic {
            "" => "000",
            "M" => "001",
            "D" => "010",
            "MD" => "011",
            "A" => "100",
            "AM" => "101",
            "AD" => "110",
            "AMD" => "111",
            _ => return Err(CodeError::InvalidDest(mnemonic.to_string())),
        };

        Ok(bits)
    }

    pub fn comp(mnemonic: &str) -> Result<&'static str, CodeError> {
        let mnemonic = mnemonic.trim();
        let bits = match mnemonic {
            "0" => "0101010",
            "1" => "0111111",
            "-1" => "0111010",
            "D" => "0001100",
            "A" => "0110000",
            "!D" => "0001101",
            "!A" => "0110001",
            "-D" => "0001111",
            "-A" => "0110011",
            "D+1" => "0011111",
            "A+1" => "0110111",
            "D-1" => "0001110",
            "A-1" => "0110010",
            "D+A" => "0000010",
            "D-A" => "0010011",
            "A-D" => "0000111",
            "D&A" => "0000000",
            "D|A" => "0010101",
            "M" => "1110000",
            "!M" => "1110001",
            "-M" => "1110011",
            "M+1" => "1110111",
            "M-1" => "1110010",
            "D+M" => "1000010",
            "D-M" => "1010011",
            "M-D" => "1000111",
            "D&M" => "1000000",
            "D|M" => "1010101",
            _ => return Err(CodeError::InvalidComp(mnemonic.to_string())),
        };

        Ok(bits)
    }

    pub fn jump(mnemonic: Option<&str>) -> Result<&'static str, CodeError> {
        let mnemonic = mnemonic.unwrap_or("").trim();
        let bits = match mnemonic {
            "" => "000",
            "JGT" => "001",
            "JEQ" => "010",
            "JGE" => "011",
            "JLT" => "100",
            "JNE" => "101",
            "JLE" => "110",
            "JMP" => "111",
            _ => return Err(CodeError::InvalidJump(mnemonic.to_string())),
        };

        Ok(bits)
    }
}

#[cfg(test)]
mod tests {
    use super::{Code, CodeError};

    #[test]
    fn dest_mnemonics_are_encoded() {
        let cases = [
            (None, "000"),
            (Some(""), "000"),
            (Some("M"), "001"),
            (Some("D"), "010"),
            (Some("MD"), "011"),
            (Some("A"), "100"),
            (Some("AM"), "101"),
            (Some("AD"), "110"),
            (Some("AMD"), "111"),
        ];

        for (mnemonic, expected) in cases {
            assert_eq!(Code::dest(mnemonic).unwrap(), expected);
        }
    }

    #[test]
    fn comp_mnemonics_are_encoded() {
        let cases = [
            ("0", "0101010"),
            ("1", "0111111"),
            ("-1", "0111010"),
            ("D", "0001100"),
            ("A", "0110000"),
            ("!D", "0001101"),
            ("!A", "0110001"),
            ("-D", "0001111"),
            ("-A", "0110011"),
            ("D+1", "0011111"),
            ("A+1", "0110111"),
            ("D-1", "0001110"),
            ("A-1", "0110010"),
            ("D+A", "0000010"),
            ("D-A", "0010011"),
            ("A-D", "0000111"),
            ("D&A", "0000000"),
            ("D|A", "0010101"),
            ("M", "1110000"),
            ("!M", "1110001"),
            ("-M", "1110011"),
            ("M+1", "1110111"),
            ("M-1", "1110010"),
            ("D+M", "1000010"),
            ("D-M", "1010011"),
            ("M-D", "1000111"),
            ("D&M", "1000000"),
            ("D|M", "1010101"),
        ];

        for (mnemonic, expected) in cases {
            assert_eq!(Code::comp(mnemonic).unwrap(), expected);
        }
    }

    #[test]
    fn jump_mnemonics_are_encoded() {
        let cases = [
            (None, "000"),
            (Some(""), "000"),
            (Some("JGT"), "001"),
            (Some("JEQ"), "010"),
            (Some("JGE"), "011"),
            (Some("JLT"), "100"),
            (Some("JNE"), "101"),
            (Some("JLE"), "110"),
            (Some("JMP"), "111"),
        ];

        for (mnemonic, expected) in cases {
            assert_eq!(Code::jump(mnemonic).unwrap(), expected);
        }
    }

    #[test]
    fn invalid_mnemonics_return_error() {
        assert_eq!(
            Code::dest(Some("BAD")).unwrap_err(),
            CodeError::InvalidDest("BAD".to_string())
        );
        assert_eq!(
            Code::comp("BAD").unwrap_err(),
            CodeError::InvalidComp("BAD".to_string())
        );
        assert_eq!(
            Code::jump(Some("BAD")).unwrap_err(),
            CodeError::InvalidJump("BAD".to_string())
        );
    }
}
