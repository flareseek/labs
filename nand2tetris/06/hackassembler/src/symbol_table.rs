use std::collections::HashMap;

pub struct SymbolTable {
    tables: HashMap<String, u16>,
    var_symbol_address: u16,
}

impl SymbolTable {
    pub fn new() -> Self {
        let tables = HashMap::<String, u16>::from([
            ("R0".to_string(), 0),
            ("R1".to_string(), 1),
            ("R2".to_string(), 2),
            ("R3".to_string(), 3),
            ("R4".to_string(), 4),
            ("R5".to_string(), 5),
            ("R6".to_string(), 6),
            ("R7".to_string(), 7),
            ("R8".to_string(), 8),
            ("R9".to_string(), 9),
            ("R10".to_string(), 10),
            ("R11".to_string(), 11),
            ("R12".to_string(), 12),
            ("R13".to_string(), 13),
            ("R14".to_string(), 14),
            ("R15".to_string(), 15),
            ("SCREEN".to_string(), 16384),
            ("KBD".to_string(), 24576),
            ("SP".to_string(), 0),
            ("LCL".to_string(), 1),
            ("ARG".to_string(), 2),
            ("THIS".to_string(), 3),
            ("THAT".to_string(), 4),
        ]);

        SymbolTable {
            tables,
            var_symbol_address: 16,
        }
    }

    // caller must check contains() before calling this.
    pub fn add_variable_entry(&mut self, symbol: &str) {
        self.add_entry(symbol, self.var_symbol_address);
        self.var_symbol_address += 1;
    }

    // caller must check contains() before calling this.
    pub fn add_entry(&mut self, symbol: &str, address: u16) {
        self.tables.insert(symbol.to_string(), address);
    }

    pub fn contains(&self, symbol: &str) -> bool {
        self.tables.contains_key(symbol)
    }

    pub fn get_address(&self, symbol: &str) -> Option<u16> {
        self.tables.get(symbol).copied()
    }
}
