use std::collections::HashMap;

#[derive(Clone, Copy)]
pub enum SymbolKind {
    Static,
    Field,
    Arg,
    Var,
}

impl SymbolKind {
    pub fn to_str(&self) -> &str {
        match self {
            SymbolKind::Static => "static",
            SymbolKind::Field => "field",
            SymbolKind::Arg => "argument",
            SymbolKind::Var => "local",
        }
    }
}

struct Symbol {
    type_str: String,
    kind: SymbolKind,
    index: u16,
}

pub struct SymbolTable {
    table: HashMap<String, Symbol>,
    static_count: u16,
    field_count: u16,
    arg_count: u16,
    var_count: u16,
}

impl SymbolTable {
    pub fn new() -> Self {
        let table = HashMap::new();
        SymbolTable {
            table,
            static_count: 0,
            field_count: 0,
            arg_count: 0,
            var_count: 0,
        }
    }

    fn inc_index(&mut self, kind: &SymbolKind) {
        match kind {
            SymbolKind::Static => self.static_count += 1,
            SymbolKind::Field => self.field_count += 1,
            SymbolKind::Arg => self.arg_count += 1,
            SymbolKind::Var => self.var_count += 1,
        }
    }

    pub fn reset(&mut self) {
        self.table.clear();
        self.static_count = 0;
        self.field_count = 0;
        self.arg_count = 0;
        self.var_count = 0;
    }

    pub fn define(&mut self, name: &str, type_str: &str, kind: SymbolKind) {
        if self.table.contains_key(name) {
            panic!("Symbol '{name}' is already defined in this scope");
        }

        let name = name.to_string();
        let type_str = type_str.to_string();
        let index = match kind {
            SymbolKind::Static => self.static_count,
            SymbolKind::Field => self.field_count,
            SymbolKind::Arg => self.arg_count,
            SymbolKind::Var => self.var_count,
        };

        let symbol = Symbol {
            type_str,
            kind,
            index,
        };
        self.table.insert(name, symbol);
        self.inc_index(&kind);
    }

    pub fn var_count(&self, kind: SymbolKind) -> u16 {
        match kind {
            SymbolKind::Static => self.static_count,
            SymbolKind::Field => self.field_count,
            SymbolKind::Arg => self.arg_count,
            SymbolKind::Var => self.var_count,
        }
    }

    pub fn kind_of(&self, name: &str) -> Option<&SymbolKind> {
        self.table.get(name).map(|s| &s.kind)
    }

    pub fn type_of(&self, name: &str) -> &str {
        &self.table.get(name).unwrap().type_str
    }

    pub fn index_of(&self, name: &str) -> u16 {
        self.table.get(name).unwrap().index
    }
}
