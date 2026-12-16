use std::collections::HashMap;

/// Tipi di dato supportati da Flowgorithm (Manuale pp. 35).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VarType {
    #[default]
    Integer,
    Real,
    String,
    Boolean,
}

impl VarType {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Integer => "Intero",
            Self::Real => "Reale",
            Self::String => "Stringa",
            Self::Boolean => "Booleano",
        }
    }

    pub fn fprg_name(self) -> &'static str {
        match self {
            Self::Integer => "Integer",
            Self::Real => "Real",
            Self::String => "String",
            Self::Boolean => "Boolean",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "intero" | "integer" | "int" => Some(Self::Integer),
            "reale" | "real" | "float" | "double" => Some(Self::Real),
            "stringa" | "string" | "str" => Some(Self::String),
            "booleano" | "boolean" | "bool" | "logico" => Some(Self::Boolean),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ForDirection {
    #[default]
    Increasing,
    Decreasing,
}

impl ForDirection {
    pub fn fprg_name(self) -> &'static str {
        match self {
            Self::Increasing => "inc",
            Self::Decreasing => "dec",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TurnDirection {
    #[default]
    Right,
    Left,
}

impl TurnDirection {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Right => "Destra",
            Self::Left => "Sinistra",
        }
    }
}

/// Modalità di apertura file in Flowgorithm v3 (`<open expression="..." mode="read|write"/>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileMode {
    #[default]
    Read,
    Write,
}

impl FileMode {
    pub fn fprg_name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Read => "Lettura",
            Self::Write => "Scrittura",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub var_type: VarType,
    pub is_array: bool,
    pub is_matrix: bool,
}

/// Istruzione strutturata di un diagramma di flusso Flowgorithm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StmtKind {
    Declare {
        names: Vec<String>,
        var_type: VarType,
        is_array: bool,
        array_size: String,
        /// Se non vuoto (con `is_array == true`), indica una Matrice 2D (`righe = array_size`, `colonne = array_cols`).
        array_cols: String,
    },
    Assign {
        variable: String,
        expression: String,
    },
    Input {
        variable: String,
    },
    Output {
        expression: String,
        newline: bool,
    },
    If {
        condition: String,
        true_branch: Vec<Statement>,
        false_branch: Vec<Statement>,
    },
    While {
        condition: String,
        body: Vec<Statement>,
    },
    Do {
        condition: String,
        body: Vec<Statement>,
    },
    For {
        variable: String,
        start: String,
        end: String,
        direction: ForDirection,
        step: String,
        body: Vec<Statement>,
    },
    Call {
        expression: String,
    },
    Comment {
        text: String,
    },
    Breakpoint {
        condition: String,
    },
    TurtleForward {
        distance: String,
        pen_down: bool,
    },
    TurtleTurn {
        angle: String,
        direction: TurnDirection,
    },
    TurtleHome,
    Open {
        expression: String,
        mode: FileMode,
    },
    Read {
        variable: String,
    },
    Write {
        expression: String,
    },
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub id: usize,
    pub kind: StmtKind,
}

impl Statement {
    pub fn new(id: usize, kind: StmtKind) -> Self {
        Self { id, kind }
    }

    /// Indica se la figura è ancora "incompleta" (visualizzata in grigio come da manuale p. 34).
    pub fn is_incomplete(&self) -> bool {
        match &self.kind {
            StmtKind::Declare {
                names,
                is_array,
                array_size,
                ..
            } => {
                names.is_empty()
                    || names.iter().all(|n| n.trim().is_empty())
                    || (*is_array && array_size.trim().is_empty())
            }
            StmtKind::Assign {
                variable,
                expression,
            } => variable.trim().is_empty() || expression.trim().is_empty(),
            StmtKind::Input { variable } => variable.trim().is_empty(),
            StmtKind::Output { expression, .. } => expression.trim().is_empty(),
            StmtKind::If { condition, .. }
            | StmtKind::While { condition, .. }
            | StmtKind::Do { condition, .. } => condition.trim().is_empty(),
            StmtKind::For {
                variable,
                start,
                end,
                ..
            } => variable.trim().is_empty() || start.trim().is_empty() || end.trim().is_empty(),
            StmtKind::Call { expression } => expression.trim().is_empty(),
            StmtKind::Comment { text } => text.trim().is_empty(),
            StmtKind::Breakpoint { .. } | StmtKind::TurtleHome | StmtKind::Close => false,
            StmtKind::TurtleForward { distance, .. } => distance.trim().is_empty(),
            StmtKind::TurtleTurn { angle, .. } => angle.trim().is_empty(),
            StmtKind::Open { expression, .. } => expression.trim().is_empty(),
            StmtKind::Read { variable } => variable.trim().is_empty(),
            StmtKind::Write { expression } => expression.trim().is_empty(),
        }
    }

    /// Testo mostrato dentro la forma nel diagramma di flusso (stile italiano Flowgorithm).
    pub fn display_text(&self) -> String {
        match &self.kind {
            StmtKind::Declare {
                names,
                var_type,
                is_array,
                array_size,
                array_cols,
            } => {
                if self.is_incomplete() {
                    "Dichiarazione".into()
                } else if *is_array && !array_cols.trim().is_empty() {
                    format!(
                        "{} {}[{}][{}]",
                        var_type.label_it(),
                        names.join(", "),
                        array_size.trim(),
                        array_cols.trim()
                    )
                } else if *is_array {
                    format!(
                        "{} {}[{}]",
                        var_type.label_it(),
                        names.join(", "),
                        array_size.trim()
                    )
                } else {
                    format!("{} {}", var_type.label_it(), names.join(", "))
                }
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                if self.is_incomplete() {
                    "Assegnazione".into()
                } else {
                    format!("{} = {}", variable.trim(), expression.trim())
                }
            }
            StmtKind::Input { variable } => {
                if self.is_incomplete() {
                    "Leggi".into()
                } else {
                    format!("Leggi {}", variable.trim())
                }
            }
            StmtKind::Output {
                expression,
                newline,
            } => {
                if self.is_incomplete() {
                    "Scrivi".into()
                } else if *newline {
                    format!("Scrivi {}", expression.trim())
                } else {
                    format!("Scrivi {} ...", expression.trim())
                }
            }
            StmtKind::If { condition, .. } => {
                if condition.trim().is_empty() {
                    "Se".into()
                } else {
                    condition.trim().to_string()
                }
            }
            StmtKind::While { condition, .. } => {
                if condition.trim().is_empty() {
                    "Mentre".into()
                } else {
                    condition.trim().to_string()
                }
            }
            StmtKind::Do { condition, .. } => {
                if condition.trim().is_empty() {
                    "Fai".into()
                } else {
                    condition.trim().to_string()
                }
            }
            StmtKind::For {
                variable,
                start,
                end,
                direction,
                step,
                ..
            } => {
                if self.is_incomplete() {
                    "Per".into()
                } else {
                    let step_s = step.trim();
                    let dir_word = match direction {
                        ForDirection::Increasing => "a",
                        ForDirection::Decreasing => "fino a",
                    };
                    if step_s.is_empty() || step_s == "1" {
                        format!(
                            "{} = {} {} {}",
                            variable.trim(),
                            start.trim(),
                            dir_word,
                            end.trim()
                        )
                    } else {
                        format!(
                            "{} = {} {} {} passo {}",
                            variable.trim(),
                            start.trim(),
                            dir_word,
                            end.trim(),
                            step_s
                        )
                    }
                }
            }
            StmtKind::Call { expression } => {
                if expression.trim().is_empty() {
                    "Chiamata".into()
                } else {
                    expression.trim().to_string()
                }
            }
            StmtKind::Comment { text } => {
                if text.trim().is_empty() {
                    "Commento".into()
                } else {
                    text.trim().to_string()
                }
            }
            StmtKind::Breakpoint { condition } => {
                if condition.trim().is_empty() {
                    "Stop".into()
                } else {
                    format!("Stop se {}", condition.trim())
                }
            }
            StmtKind::TurtleForward { distance, pen_down } => {
                if distance.trim().is_empty() {
                    "Avanza".into()
                } else if *pen_down {
                    format!("Avanza {}", distance.trim())
                } else {
                    format!("Sposta {}", distance.trim())
                }
            }
            StmtKind::TurtleTurn { angle, direction } => {
                if angle.trim().is_empty() {
                    "Ruota".into()
                } else {
                    format!("Ruota {} {}°", direction.label_it(), angle.trim())
                }
            }
            StmtKind::TurtleHome => "Punto iniziale".into(),
            StmtKind::Open { expression, mode } => {
                if expression.trim().is_empty() {
                    "Apri file".into()
                } else {
                    format!("Apri {} ({})", expression.trim(), mode.label_it())
                }
            }
            StmtKind::Read { variable } => {
                if variable.trim().is_empty() {
                    "Leggi da file".into()
                } else {
                    format!("Leggi file {}", variable.trim())
                }
            }
            StmtKind::Write { expression } => {
                if expression.trim().is_empty() {
                    "Scrivi su file".into()
                } else {
                    format!("Scrivi file {}", expression.trim())
                }
            }
            StmtKind::Close => "Chiudi file".into(),
        }
    }
}

/// Funzione del programma (Main + eventuali funzioni utente).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: Option<VarType>,
    pub return_var: String,
    pub body: Vec<Statement>,
}

impl Function {
    pub fn main_empty() -> Self {
        Self {
            name: "Main".into(),
            params: Vec::new(),
            return_type: None,
            return_var: String::new(),
            body: Vec::new(),
        }
    }

    pub fn display_header(&self) -> String {
        if self.name.eq_ignore_ascii_case("Main") {
            "Inizio".into()
        } else {
            let params: Vec<String> = self
                .params
                .iter()
                .map(|p| {
                    if p.is_matrix {
                        format!("{} {}[][]", p.var_type.label_it(), p.name)
                    } else if p.is_array {
                        format!("{} {}[]", p.var_type.label_it(), p.name)
                    } else {
                        format!("{} {}", p.var_type.label_it(), p.name)
                    }
                })
                .collect();
            format!("{}({})", self.name, params.join(", "))
        }
    }

    pub fn display_footer(&self) -> String {
        if self.return_type.is_some() && !self.return_var.trim().is_empty() {
            return format!("Ritorna {}", self.return_var.trim());
        }
        "Fine".into()
    }
}

/// Percorso di un punto di inserimento all'interno dell'albero di una funzione.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InsertLocation {
    /// None = corpo radice della funzione; Some((stmt_id, branch)) = ramo interno
    /// branch: 0 = body / true_branch, 1 = false_branch
    pub parent: Option<(usize, u8)>,
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ProgramMetadata {
    pub name: String,
    pub authors: String,
    pub about: String,
    pub saved: String,
}

/// Intero programma Flowgorithm (equivalente a un file `.fprg`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub metadata: ProgramMetadata,
    pub functions: Vec<Function>,
    pub next_id: usize,
}

impl Program {
    /// Nuovo diagramma vuoto: contiene solo Main (Inizio -> Fine), come in Flowgorithm.
    pub fn new() -> Self {
        Self {
            metadata: ProgramMetadata::default(),
            functions: vec![Function::main_empty()],
            next_id: 1,
        }
    }

    pub fn alloc_id(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn reassign_ids(&mut self, stmt: &mut Statement) {
        stmt.id = self.alloc_id();
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                for s in true_branch {
                    self.reassign_ids(s);
                }
                for s in false_branch {
                    self.reassign_ids(s);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                for s in body {
                    self.reassign_ids(s);
                }
            }
            _ => {}
        }
    }

    pub fn insert_at(&mut self, func_idx: usize, loc: &InsertLocation, stmt: Statement) -> bool {
        let Some(func) = self.functions.get_mut(func_idx) else {
            return false;
        };
        if let Some(vec) = resolve_branch_mut(&mut func.body, loc.parent) {
            let idx = loc.index.min(vec.len());
            vec.insert(idx, stmt);
            true
        } else {
            false
        }
    }

    pub fn find_stmt(&self, func_idx: usize, id: usize) -> Option<&Statement> {
        let func = self.functions.get(func_idx)?;
        find_stmt_in(&func.body, id)
    }

    pub fn find_stmt_mut(&mut self, func_idx: usize, id: usize) -> Option<&mut Statement> {
        let func = self.functions.get_mut(func_idx)?;
        find_stmt_in_mut(&mut func.body, id)
    }

    pub fn remove_stmt(&mut self, func_idx: usize, id: usize) -> Option<Statement> {
        let func = self.functions.get_mut(func_idx)?;
        remove_stmt_in(&mut func.body, id)
    }

    pub fn remove_all_breakpoints(&mut self) -> usize {
        let mut removed = 0;
        for func in &mut self.functions {
            removed += remove_breakpoints_in(&mut func.body);
        }
        removed
    }

    pub fn count_statements(&self, func_idx: usize) -> usize {
        self.functions
            .get(func_idx)
            .map(|f| count_stmts_in(&f.body))
            .unwrap_or(0)
    }

    /// Programma di esempio didattico (Indovina il numero / Somma con ciclo).
    pub fn example_sum_loop() -> Self {
        let mut p = Self::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["n".into(), "i".into(), "somma".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "somma".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Quanti numeri vuoi sommare?\"".into(),
                    newline: true,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Input {
                    variable: "n".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::For {
                    variable: "i".into(),
                    start: "1".into(),
                    end: "n".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Assign {
                            variable: "somma".into(),
                            expression: "somma + i".into(),
                        },
                    )],
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"La somma da 1 a \" & n & \" è \" & somma".into(),
                    newline: true,
                },
            ),
        ];
        p.functions[0].body = stmts;
        p.metadata.name = "Somma dei primi N numeri".into();
        p
    }

    /// Programma di esempio Tartaruga (Disegno stella / poligono).
    pub fn example_turtle_star() -> Self {
        let mut p = Self::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["i".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::TurtleHome),
            Statement::new(
                p.alloc_id(),
                StmtKind::For {
                    variable: "i".into(),
                    start: "1".into(),
                    end: "36".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::TurtleForward {
                                distance: "120".into(),
                                pen_down: true,
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::TurtleTurn {
                                angle: "170".into(),
                                direction: TurnDirection::Right,
                            },
                        ),
                    ],
                },
            ),
        ];
        p.functions[0].body = stmts;
        p.metadata.name = "Stella Tartaruga".into();
        p
    }

    /// Esempio didattico: verifica se un numero intero è pari o dispari (`Se`).
    pub fn example_even_odd() -> Self {
        let mut p = Self::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["n".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Inserisci un numero intero:\"".into(),
                    newline: true,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Input {
                    variable: "n".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::If {
                    condition: "n % 2 == 0".into(),
                    true_branch: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Output {
                            expression: "n & \" è PARI\"".into(),
                            newline: true,
                        },
                    )],
                    false_branch: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Output {
                            expression: "n & \" è DISPARI\"".into(),
                            newline: true,
                        },
                    )],
                },
            ),
        ];
        p.functions[0].body = stmts;
        p.metadata.name = "Pari o Dispari".into();
        p
    }

    /// Esempio didattico: trova il massimo tra N numeri inseriti (`Per` + `Se`).
    pub fn example_max_of_n() -> Self {
        let mut p = Self::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["n".into(), "i".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["valore".into(), "massimo".into()],
                    var_type: VarType::Real,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Quanti numeri vuoi confrontare?\"".into(),
                    newline: true,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Input {
                    variable: "n".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::For {
                    variable: "i".into(),
                    start: "1".into(),
                    end: "n".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Output {
                                expression: "\"Inserisci il numero \" & i & \":\"".into(),
                                newline: true,
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Input {
                                variable: "valore".into(),
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::If {
                                condition: "i == 1".into(),
                                true_branch: vec![Statement::new(
                                    p.alloc_id(),
                                    StmtKind::Assign {
                                        variable: "massimo".into(),
                                        expression: "valore".into(),
                                    },
                                )],
                                false_branch: vec![Statement::new(
                                    p.alloc_id(),
                                    StmtKind::If {
                                        condition: "valore > massimo".into(),
                                        true_branch: vec![Statement::new(
                                            p.alloc_id(),
                                            StmtKind::Assign {
                                                variable: "massimo".into(),
                                                expression: "valore".into(),
                                            },
                                        )],
                                        false_branch: Vec::new(),
                                    },
                                )],
                            },
                        ),
                    ],
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Il valore massimo è: \" & massimo".into(),
                    newline: true,
                },
            ),
        ];
        p.functions[0].body = stmts;
        p.metadata.name = "Massimo di N numeri".into();
        p
    }

    /// Esempio didattico: calcolo della media dei voti con Array 1D.
    pub fn example_array_average() -> Self {
        let mut p = Self::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["n".into(), "i".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Quanti voti vuoi inserire?\"".into(),
                    newline: true,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Input {
                    variable: "n".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["voti".into()],
                    var_type: VarType::Real,
                    is_array: true,
                    array_size: "n".into(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["somma".into(), "media".into()],
                    var_type: VarType::Real,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "somma".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::For {
                    variable: "i".into(),
                    start: "0".into(),
                    end: "n - 1".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Output {
                                expression: "\"Voto #\" & (i + 1) & \":\"".into(),
                                newline: true,
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Input {
                                variable: "voti[i]".into(),
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Assign {
                                variable: "somma".into(),
                                expression: "somma + voti[i]".into(),
                            },
                        ),
                    ],
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "media".into(),
                    expression: "somma / n".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"La media dei voti è: \" & media".into(),
                    newline: true,
                },
            ),
        ];
        p.functions[0].body = stmts;
        p.metadata.name = "Media voti (Array 1D)".into();
        p
    }

    /// Esempio didattico: tavola pitagorica 3x3 e somma della diagonale principale (Matrice 2D).
    pub fn example_matrix_2d() -> Self {
        let mut p = Self::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["mat".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "3".into(),
                    array_cols: "3".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["i".into(), "j".into(), "diag".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "diag".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::For {
                    variable: "i".into(),
                    start: "0".into(),
                    end: "Rows(mat) - 1".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::For {
                            variable: "j".into(),
                            start: "0".into(),
                            end: "Cols(mat) - 1".into(),
                            direction: ForDirection::Increasing,
                            step: "1".into(),
                            body: vec![
                                Statement::new(
                                    p.alloc_id(),
                                    StmtKind::Assign {
                                        variable: "mat[i][j]".into(),
                                        expression: "(i + 1) * (j + 1)".into(),
                                    },
                                ),
                                Statement::new(
                                    p.alloc_id(),
                                    StmtKind::If {
                                        condition: "i == j".into(),
                                        true_branch: vec![Statement::new(
                                            p.alloc_id(),
                                            StmtKind::Assign {
                                                variable: "diag".into(),
                                                expression: "diag + mat[i][j]".into(),
                                            },
                                        )],
                                        false_branch: Vec::new(),
                                    },
                                ),
                            ],
                        },
                    )],
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Somma diagonale principale (3x3): \" & diag".into(),
                    newline: true,
                },
            ),
        ];
        p.functions[0].body = stmts;
        p.metadata.name = "Matrice 2D (Diagonale 3x3)".into();
        p
    }

    // =========================================================================
    // Serializzazione e Parsing XML .fprg (Formato ufficiale Flowgorithm)
    // =========================================================================

    pub fn to_fprg_xml(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\"?>\n");
        out.push_str("<flowgorithm fileversion=\"3.0\">\n");
        out.push_str("    <attributes>\n");
        out.push_str(&format!(
            "        <attribute name=\"name\" value=\"{}\"/>\n",
            xml_escape(&self.metadata.name)
        ));
        out.push_str(&format!(
            "        <attribute name=\"authors\" value=\"{}\"/>\n",
            xml_escape(&self.metadata.authors)
        ));
        out.push_str(&format!(
            "        <attribute name=\"about\" value=\"{}\"/>\n",
            xml_escape(&self.metadata.about)
        ));
        out.push_str(&format!(
            "        <attribute name=\"saved\" value=\"{}\"/>\n",
            xml_escape(&self.metadata.saved)
        ));
        out.push_str("    </attributes>\n");
        for func in &self.functions {
            let ret_type = func.return_type.map_or("None", |t| t.fprg_name());
            out.push_str(&format!(
                "    <function name=\"{}\" type=\"{}\" variable=\"{}\">\n",
                xml_escape(&func.name),
                ret_type,
                xml_escape(&func.return_var)
            ));
            if func.params.is_empty() {
                out.push_str("        <parameters/>\n");
            } else {
                out.push_str("        <parameters>\n");
                for param in &func.params {
                    if param.is_matrix {
                        out.push_str(&format!(
                            "            <parameter name=\"{}\" type=\"{}\" array=\"True\" matrix=\"True\"/>\n",
                            xml_escape(&param.name),
                            param.var_type.fprg_name()
                        ));
                    } else {
                        out.push_str(&format!(
                            "            <parameter name=\"{}\" type=\"{}\" array=\"{}\"/>\n",
                            xml_escape(&param.name),
                            param.var_type.fprg_name(),
                            if param.is_array { "True" } else { "False" }
                        ));
                    }
                }
                out.push_str("        </parameters>\n");
            }
            out.push_str("        <body>\n");
            write_stmts_xml(&func.body, 3, &mut out);
            out.push_str("        </body>\n");
            out.push_str("    </function>\n");
        }
        out.push_str("</flowgorithm>\n");
        out
    }

    pub fn from_fprg_xml(xml: &str) -> Result<Self, String> {
        let trimmed = xml.trim_start_matches('\u{feff}').trim_start();
        if trimmed.starts_with("%PDF-") {
            return Err(
                "Questo file è un documento PDF rinominato in .fprg, non un diagramma Flowgorithm XML."
                    .into(),
            );
        }
        let mut parser = XmlReader::new(trimmed);
        let mut program = Program {
            metadata: ProgramMetadata::default(),
            functions: Vec::new(),
            next_id: 1,
        };
        let mut found_root = false;
        while let Some(tok) = parser.next_token()? {
            match tok {
                XmlToken::Start { name, attrs, .. } if name == "flowgorithm" => {
                    found_root = true;
                    let _ = attrs;
                }
                XmlToken::Start { name, attrs, .. } if name == "attribute" => {
                    let k = attrs.get("name").map(String::as_str).unwrap_or("");
                    let v = attrs.get("value").cloned().unwrap_or_default();
                    match k {
                        "name" => program.metadata.name = v,
                        "authors" => program.metadata.authors = v,
                        "about" => program.metadata.about = v,
                        "saved" => program.metadata.saved = v,
                        _ => {}
                    }
                }
                XmlToken::Start {
                    name,
                    attrs,
                    self_closing,
                } if name == "function" => {
                    let fname = attrs.get("name").cloned().unwrap_or_else(|| "Main".into());
                    let rtype = attrs.get("type").and_then(|t| {
                        if t == "None" {
                            None
                        } else {
                            VarType::parse(t)
                        }
                    });
                    let rvar = attrs.get("variable").cloned().unwrap_or_default();
                    let mut func = Function {
                        name: fname,
                        params: Vec::new(),
                        return_type: rtype,
                        return_var: rvar,
                        body: Vec::new(),
                    };
                    if !self_closing {
                        parse_function_inner(&mut parser, &mut func, &mut program.next_id)?;
                    }
                    program.functions.push(func);
                }
                _ => {}
            }
        }
        if !found_root || program.functions.is_empty() {
            return Err("File .fprg non valido: manca il tag <flowgorithm> o <function>.".into());
        }
        Ok(program)
    }

    /// Importa il vecchio formato lineare `.flow` (`FLOWRUST1`) convertendolo nel nuovo AST.
    pub fn from_legacy_flow(text: &str) -> Result<Self, String> {
        type LegacyNode = (String, String, Option<usize>, Option<usize>, VarType);
        let mut lines = text.lines();
        if lines.next() != Some("FLOWRUST1") {
            return Err("Formato file non riconosciuto.".into());
        }
        let mut nodes: HashMap<usize, LegacyNode> = HashMap::new();
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() < 5 {
                continue;
            }
            let id = fields[0].parse::<usize>().map_err(|_| "ID non valido")?;
            let kind = fields[1].to_string();
            let body = fields[2]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\\", "\\");
            let next = if fields[3] == "-" {
                None
            } else {
                fields[3].parse::<usize>().ok()
            };
            let alt = if fields[4] == "-" {
                None
            } else {
                fields[4].parse::<usize>().ok()
            };
            let vt = fields
                .get(5)
                .and_then(|s| VarType::parse(s))
                .unwrap_or(VarType::Real);
            nodes.insert(id, (kind, body, next, alt, vt));
        }

        let mut program = Program::new();
        let mut visited = std::collections::HashSet::new();
        let mut declared = std::collections::HashSet::new();

        fn build_chain(
            start: Option<usize>,
            nodes: &HashMap<usize, LegacyNode>,
            visited: &mut std::collections::HashSet<usize>,
            declared: &mut std::collections::HashSet<String>,
            program: &mut Program,
        ) -> Vec<Statement> {
            let mut out = Vec::new();
            let mut cur = start;
            while let Some(id) = cur {
                if !visited.insert(id) {
                    break;
                }
                let Some((kind, body, next, alt, vt)) = nodes.get(&id) else {
                    break;
                };
                match kind.as_str() {
                    "inizio" => {
                        cur = *next;
                    }
                    "fine" => {
                        break;
                    }
                    "input" => {
                        let name = body.trim().to_string();
                        if !name.is_empty() && declared.insert(name.to_lowercase()) {
                            let did = program.alloc_id();
                            out.push(Statement::new(
                                did,
                                StmtKind::Declare {
                                    names: vec![name.clone()],
                                    var_type: *vt,
                                    is_array: false,
                                    array_size: String::new(),
                                    array_cols: String::new(),
                                },
                            ));
                        }
                        let sid = program.alloc_id();
                        out.push(Statement::new(sid, StmtKind::Input { variable: name }));
                        cur = *next;
                    }
                    "assegnazione" => {
                        if let Some((var, expr)) = body.split_once('=') {
                            let var_name = var.trim().to_string();
                            if !var_name.is_empty() && declared.insert(var_name.to_lowercase()) {
                                let did = program.alloc_id();
                                out.push(Statement::new(
                                    did,
                                    StmtKind::Declare {
                                        names: vec![var_name.clone()],
                                        var_type: VarType::Real,
                                        is_array: false,
                                        array_size: String::new(),
                                        array_cols: String::new(),
                                    },
                                ));
                            }
                            let sid = program.alloc_id();
                            out.push(Statement::new(
                                sid,
                                StmtKind::Assign {
                                    variable: var_name,
                                    expression: expr.trim().to_string(),
                                },
                            ));
                        }
                        cur = *next;
                    }
                    "output" => {
                        let sid = program.alloc_id();
                        // Converte eventuale sintassi legacy "Testo {var}" in espressione Flowgorithm
                        let expr = convert_legacy_output(body);
                        out.push(Statement::new(
                            sid,
                            StmtKind::Output {
                                expression: expr,
                                newline: true,
                            },
                        ));
                        cur = *next;
                    }
                    "decisione" => {
                        let sid = program.alloc_id();
                        let t_branch = build_chain(*next, nodes, visited, declared, program);
                        let f_branch = build_chain(*alt, nodes, visited, declared, program);
                        out.push(Statement::new(
                            sid,
                            StmtKind::If {
                                condition: body.clone(),
                                true_branch: t_branch,
                                false_branch: f_branch,
                            },
                        ));
                        break;
                    }
                    _ => {
                        cur = *next;
                    }
                }
            }
            out
        }

        let body = build_chain(Some(0), &nodes, &mut visited, &mut declared, &mut program);
        program.functions[0].body = body;
        Ok(program)
    }
}

fn convert_legacy_output(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('"') && trimmed.ends_with('"') {
        return trimmed.to_string();
    }
    if !trimmed.contains('{') {
        // Se è un identificatore semplice lo teniamo così, altrimenti lo quotiamo
        if trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
            && trimmed
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        {
            return trimmed.to_string();
        }
        return format!("\"{}\"", trimmed.replace('"', "'"));
    }
    let mut parts = Vec::new();
    let mut rest = trimmed;
    while let Some(s) = rest.find('{') {
        if s > 0 {
            parts.push(format!("\"{}\"", &rest[..s]));
        }
        if let Some(e) = rest[s + 1..].find('}') {
            let var = rest[s + 1..s + 1 + e].trim();
            if !var.is_empty() {
                parts.push(var.to_string());
            }
            rest = &rest[s + 2 + e..];
        } else {
            break;
        }
    }
    if !rest.is_empty() {
        parts.push(format!("\"{rest}\""));
    }
    parts.join(" & ")
}

// =============================================================================
// Helper ricorsivi sull'albero
// =============================================================================

fn resolve_branch_mut(
    stmts: &mut Vec<Statement>,
    parent: Option<(usize, u8)>,
) -> Option<&mut Vec<Statement>> {
    let Some((target_id, branch)) = parent else {
        return Some(stmts);
    };
    for stmt in stmts.iter_mut() {
        if stmt.id == target_id {
            return match &mut stmt.kind {
                StmtKind::If {
                    true_branch,
                    false_branch,
                    ..
                } => Some(if branch == 0 {
                    true_branch
                } else {
                    false_branch
                }),
                StmtKind::While { body, .. }
                | StmtKind::Do { body, .. }
                | StmtKind::For { body, .. } => Some(body),
                _ => None,
            };
        }
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(found) = resolve_branch_mut(true_branch, parent) {
                    return Some(found);
                }
                if let Some(found) = resolve_branch_mut(false_branch, parent) {
                    return Some(found);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(found) = resolve_branch_mut(body, parent) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_stmt_in(stmts: &[Statement], id: usize) -> Option<&Statement> {
    for stmt in stmts {
        if stmt.id == id {
            return Some(stmt);
        }
        match &stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(s) = find_stmt_in(true_branch, id) {
                    return Some(s);
                }
                if let Some(s) = find_stmt_in(false_branch, id) {
                    return Some(s);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(s) = find_stmt_in(body, id) {
                    return Some(s);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_stmt_in_mut(stmts: &mut [Statement], id: usize) -> Option<&mut Statement> {
    for stmt in stmts {
        if stmt.id == id {
            return Some(stmt);
        }
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(s) = find_stmt_in_mut(true_branch, id) {
                    return Some(s);
                }
                if let Some(s) = find_stmt_in_mut(false_branch, id) {
                    return Some(s);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(s) = find_stmt_in_mut(body, id) {
                    return Some(s);
                }
            }
            _ => {}
        }
    }
    None
}

fn remove_stmt_in(stmts: &mut Vec<Statement>, id: usize) -> Option<Statement> {
    if let Some(pos) = stmts.iter().position(|s| s.id == id) {
        return Some(stmts.remove(pos));
    }
    for stmt in stmts.iter_mut() {
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(s) = remove_stmt_in(true_branch, id) {
                    return Some(s);
                }
                if let Some(s) = remove_stmt_in(false_branch, id) {
                    return Some(s);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(s) = remove_stmt_in(body, id) {
                    return Some(s);
                }
            }
            _ => {}
        }
    }
    None
}

fn remove_breakpoints_in(stmts: &mut Vec<Statement>) -> usize {
    let before = stmts.len();
    stmts.retain(|s| !matches!(s.kind, StmtKind::Breakpoint { .. }));
    let mut removed = before - stmts.len();
    for stmt in stmts.iter_mut() {
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                removed += remove_breakpoints_in(true_branch);
                removed += remove_breakpoints_in(false_branch);
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                removed += remove_breakpoints_in(body);
            }
            _ => {}
        }
    }
    removed
}

fn count_stmts_in(stmts: &[Statement]) -> usize {
    let mut count = stmts.len();
    for s in stmts {
        match &s.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                count += count_stmts_in(true_branch) + count_stmts_in(false_branch);
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                count += count_stmts_in(body);
            }
            _ => {}
        }
    }
    count
}

// =============================================================================
// XML Writer & Reader leggeri (zero dipendenze esterne)
// =============================================================================

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xml_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(rel_end) = s[i..].find(';') {
                let entity = &s[i + 1..i + rel_end];
                let decoded = match entity {
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "amp" => Some('&'),
                    _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                        u32::from_str_radix(&entity[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    _ if entity.starts_with('#') => {
                        entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += rel_end + 1;
                    continue;
                }
            }
        }
        if let Some(ch) = s[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Decodifica byte di testo gestendo sia UTF-8 che Windows-1252 / Latin-1 (molto comune nei .cpp scolastici).
pub fn decode_text_lossy(bytes: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(bytes) {
        s.to_owned()
    } else {
        bytes.iter().map(|&b| b as char).collect()
    }
}

/// Legge un file di testo gestendo sia UTF-8 che Windows-1252 / Latin-1 (molto comune nei .cpp scolastici).
#[cfg(not(target_arch = "wasm32"))]
pub fn read_text_lossy(path: &std::path::Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok(decode_text_lossy(&bytes))
}

fn write_stmts_xml(stmts: &[Statement], indent: usize, out: &mut String) {
    let pad = "    ".repeat(indent);
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Declare {
                names,
                var_type,
                is_array,
                array_size,
                array_cols,
            } => {
                if *is_array && !array_cols.trim().is_empty() {
                    out.push_str(&format!(
                        "{pad}<declare name=\"{}\" type=\"{}\" array=\"True\" size=\"{}\" cols=\"{}\"/>\n",
                        xml_escape(&names.join(", ")),
                        var_type.fprg_name(),
                        xml_escape(array_size),
                        xml_escape(array_cols)
                    ));
                } else {
                    out.push_str(&format!(
                        "{pad}<declare name=\"{}\" type=\"{}\" array=\"{}\" size=\"{}\"/>\n",
                        xml_escape(&names.join(", ")),
                        var_type.fprg_name(),
                        if *is_array { "True" } else { "False" },
                        xml_escape(array_size)
                    ));
                }
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                out.push_str(&format!(
                    "{pad}<assign variable=\"{}\" expression=\"{}\"/>\n",
                    xml_escape(variable),
                    xml_escape(expression)
                ));
            }
            StmtKind::Input { variable } => {
                out.push_str(&format!(
                    "{pad}<input variable=\"{}\"/>\n",
                    xml_escape(variable)
                ));
            }
            StmtKind::Output {
                expression,
                newline,
            } => {
                out.push_str(&format!(
                    "{pad}<output expression=\"{}\" newline=\"{}\"/>\n",
                    xml_escape(expression),
                    if *newline { "True" } else { "False" }
                ));
            }
            StmtKind::If {
                condition,
                true_branch,
                false_branch,
            } => {
                out.push_str(&format!(
                    "{pad}<if expression=\"{}\">\n",
                    xml_escape(condition)
                ));
                out.push_str(&format!("{pad}    <then>\n"));
                write_stmts_xml(true_branch, indent + 2, out);
                out.push_str(&format!("{pad}    </then>\n"));
                out.push_str(&format!("{pad}    <else>\n"));
                write_stmts_xml(false_branch, indent + 2, out);
                out.push_str(&format!("{pad}    </else>\n"));
                out.push_str(&format!("{pad}</if>\n"));
            }
            StmtKind::While { condition, body } => {
                out.push_str(&format!(
                    "{pad}<while expression=\"{}\">\n",
                    xml_escape(condition)
                ));
                write_stmts_xml(body, indent + 1, out);
                out.push_str(&format!("{pad}</while>\n"));
            }
            StmtKind::Do { condition, body } => {
                out.push_str(&format!(
                    "{pad}<do expression=\"{}\">\n",
                    xml_escape(condition)
                ));
                write_stmts_xml(body, indent + 1, out);
                out.push_str(&format!("{pad}</do>\n"));
            }
            StmtKind::For {
                variable,
                start,
                end,
                direction,
                step,
                body,
            } => {
                out.push_str(&format!(
                    "{pad}<for variable=\"{}\" start=\"{}\" end=\"{}\" direction=\"{}\" step=\"{}\">\n",
                    xml_escape(variable),
                    xml_escape(start),
                    xml_escape(end),
                    direction.fprg_name(),
                    xml_escape(step)
                ));
                write_stmts_xml(body, indent + 1, out);
                out.push_str(&format!("{pad}</for>\n"));
            }
            StmtKind::Call { expression } => {
                out.push_str(&format!(
                    "{pad}<call expression=\"{}\"/>\n",
                    xml_escape(expression)
                ));
            }
            StmtKind::Comment { text } => {
                out.push_str(&format!("{pad}<comment text=\"{}\"/>\n", xml_escape(text)));
            }
            StmtKind::Breakpoint { condition } => {
                out.push_str(&format!(
                    "{pad}<breakpoint expression=\"{}\"/>\n",
                    xml_escape(condition)
                ));
            }
            StmtKind::TurtleForward { distance, pen_down } => {
                out.push_str(&format!(
                    "{pad}<forward expression=\"{}\" pen=\"{}\"/>\n",
                    xml_escape(distance),
                    if *pen_down { "True" } else { "False" }
                ));
            }
            StmtKind::TurtleTurn { angle, direction } => {
                out.push_str(&format!(
                    "{pad}<turn expression=\"{}\" rotate=\"{}\"/>\n",
                    xml_escape(angle),
                    match direction {
                        TurnDirection::Right => "right",
                        TurnDirection::Left => "left",
                    }
                ));
            }
            StmtKind::TurtleHome => {
                out.push_str(&format!("{pad}<home/>\n"));
            }
            StmtKind::Open { expression, mode } => {
                out.push_str(&format!(
                    "{pad}<open expression=\"{}\" mode=\"{}\"/>\n",
                    xml_escape(expression),
                    mode.fprg_name()
                ));
            }
            StmtKind::Read { variable } => {
                out.push_str(&format!(
                    "{pad}<read variable=\"{}\"/>\n",
                    xml_escape(variable)
                ));
            }
            StmtKind::Write { expression } => {
                out.push_str(&format!(
                    "{pad}<write expression=\"{}\"/>\n",
                    xml_escape(expression)
                ));
            }
            StmtKind::Close => {
                out.push_str(&format!("{pad}<close/>\n"));
            }
        }
    }
}

enum XmlToken {
    Start {
        name: String,
        attrs: HashMap<String, String>,
        self_closing: bool,
    },
    End {
        name: String,
    },
}

struct XmlReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> XmlReader<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn next_token(&mut self) -> Result<Option<XmlToken>, String> {
        loop {
            while self.pos < self.bytes.len() && self.bytes[self.pos] != b'<' {
                self.pos += 1;
            }
            if self.pos >= self.bytes.len() {
                return Ok(None);
            }
            self.pos += 1; // skip '<'
            if self.pos >= self.bytes.len() {
                return Ok(None);
            }
            // Skip <?xml ... ?> and <!-- ... -->
            if self.bytes[self.pos] == b'?' {
                while self.pos + 1 < self.bytes.len()
                    && !(self.bytes[self.pos] == b'?' && self.bytes[self.pos + 1] == b'>')
                {
                    self.pos += 1;
                }
                self.pos = (self.pos + 2).min(self.bytes.len());
                continue;
            }
            if self.bytes[self.pos] == b'!' {
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'>' {
                    self.pos += 1;
                }
                self.pos = (self.pos + 1).min(self.bytes.len());
                continue;
            }
            if self.bytes[self.pos] == b'/' {
                self.pos += 1;
                let start = self.pos;
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'>' {
                    self.pos += 1;
                }
                let name = String::from_utf8_lossy(&self.bytes[start..self.pos])
                    .trim()
                    .to_string();
                self.pos = (self.pos + 1).min(self.bytes.len());
                return Ok(Some(XmlToken::End { name }));
            }

            let name_start = self.pos;
            while self.pos < self.bytes.len()
                && !self.bytes[self.pos].is_ascii_whitespace()
                && self.bytes[self.pos] != b'>'
                && self.bytes[self.pos] != b'/'
            {
                self.pos += 1;
            }
            let name = String::from_utf8_lossy(&self.bytes[name_start..self.pos]).to_string();
            let mut attrs = HashMap::new();
            let mut self_closing = false;

            loop {
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                    self.pos += 1;
                }
                if self.pos >= self.bytes.len() {
                    break;
                }
                if self.bytes[self.pos] == b'/' {
                    self_closing = true;
                    self.pos += 1;
                    if self.pos < self.bytes.len() && self.bytes[self.pos] == b'>' {
                        self.pos += 1;
                    }
                    break;
                }
                if self.bytes[self.pos] == b'>' {
                    self.pos += 1;
                    break;
                }
                let k_start = self.pos;
                while self.pos < self.bytes.len()
                    && self.bytes[self.pos] != b'='
                    && self.bytes[self.pos] != b'>'
                {
                    self.pos += 1;
                }
                let key = String::from_utf8_lossy(&self.bytes[k_start..self.pos])
                    .trim()
                    .to_string();
                if self.pos < self.bytes.len() && self.bytes[self.pos] == b'=' {
                    self.pos += 1;
                }
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                    self.pos += 1;
                }
                if self.pos < self.bytes.len()
                    && (self.bytes[self.pos] == b'"' || self.bytes[self.pos] == b'\'')
                {
                    let quote = self.bytes[self.pos];
                    self.pos += 1;
                    let v_start = self.pos;
                    while self.pos < self.bytes.len() && self.bytes[self.pos] != quote {
                        self.pos += 1;
                    }
                    let val =
                        xml_unescape(&String::from_utf8_lossy(&self.bytes[v_start..self.pos]));
                    if self.pos < self.bytes.len() {
                        self.pos += 1;
                    }
                    attrs.insert(key, val);
                }
            }

            return Ok(Some(XmlToken::Start {
                name,
                attrs,
                self_closing,
            }));
        }
    }
}

fn parse_function_inner(
    reader: &mut XmlReader<'_>,
    func: &mut Function,
    next_id: &mut usize,
) -> Result<(), String> {
    while let Some(tok) = reader.next_token()? {
        match tok {
            XmlToken::End { name } if name == "function" => break,
            XmlToken::Start { name, attrs, .. } if name == "parameter" => {
                let pname = attrs.get("name").cloned().unwrap_or_default();
                let ptype = attrs
                    .get("type")
                    .and_then(|s| VarType::parse(s))
                    .unwrap_or(VarType::Integer);
                let is_matrix = attrs
                    .get("matrix")
                    .is_some_and(|s| s.eq_ignore_ascii_case("true"));
                let is_array = is_matrix
                    || attrs
                        .get("array")
                        .is_some_and(|s| s.eq_ignore_ascii_case("true"));
                if !pname.is_empty() {
                    func.params.push(Parameter {
                        name: pname,
                        var_type: ptype,
                        is_array,
                        is_matrix,
                    });
                }
            }
            XmlToken::Start {
                name,
                self_closing: false,
                ..
            } if name == "body" => {
                func.body = parse_stmts_until(reader, "body", next_id)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn parse_stmts_until(
    reader: &mut XmlReader<'_>,
    end_tag: &str,
    next_id: &mut usize,
) -> Result<Vec<Statement>, String> {
    let mut out = Vec::new();
    while let Some(tok) = reader.next_token()? {
        match tok {
            XmlToken::End { name } if name == end_tag => break,
            XmlToken::Start {
                name,
                attrs,
                self_closing,
            } => {
                let id = *next_id;
                *next_id += 1;
                let stmt = match name.as_str() {
                    "declare" => {
                        let raw_names = attrs.get("name").cloned().unwrap_or_default();
                        let names = raw_names
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        let var_type = attrs
                            .get("type")
                            .and_then(|s| VarType::parse(s))
                            .unwrap_or(VarType::Integer);
                        let is_array = attrs
                            .get("array")
                            .is_some_and(|s| s.eq_ignore_ascii_case("true"));
                        let array_size = attrs.get("size").cloned().unwrap_or_default();
                        let array_cols = attrs.get("cols").cloned().unwrap_or_default();
                        Statement::new(
                            id,
                            StmtKind::Declare {
                                names,
                                var_type,
                                is_array,
                                array_size,
                                array_cols,
                            },
                        )
                    }
                    "assign" => Statement::new(
                        id,
                        StmtKind::Assign {
                            variable: attrs.get("variable").cloned().unwrap_or_default(),
                            expression: attrs.get("expression").cloned().unwrap_or_default(),
                        },
                    ),
                    "input" => Statement::new(
                        id,
                        StmtKind::Input {
                            variable: attrs.get("variable").cloned().unwrap_or_default(),
                        },
                    ),
                    "output" => Statement::new(
                        id,
                        StmtKind::Output {
                            expression: attrs.get("expression").cloned().unwrap_or_default(),
                            newline: !attrs
                                .get("newline")
                                .is_some_and(|s| s.eq_ignore_ascii_case("false")),
                        },
                    ),
                    "if" => {
                        let condition = attrs.get("expression").cloned().unwrap_or_default();
                        let mut true_branch = Vec::new();
                        let mut false_branch = Vec::new();
                        if !self_closing {
                            while let Some(inner) = reader.next_token()? {
                                match inner {
                                    XmlToken::End { name } if name == "if" => break,
                                    XmlToken::Start {
                                        name,
                                        self_closing: false,
                                        ..
                                    } if name == "then" => {
                                        true_branch = parse_stmts_until(reader, "then", next_id)?;
                                    }
                                    XmlToken::Start {
                                        name,
                                        self_closing: false,
                                        ..
                                    } if name == "else" => {
                                        false_branch = parse_stmts_until(reader, "else", next_id)?;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        Statement::new(
                            id,
                            StmtKind::If {
                                condition,
                                true_branch,
                                false_branch,
                            },
                        )
                    }
                    "while" => {
                        let condition = attrs.get("expression").cloned().unwrap_or_default();
                        let body = if self_closing {
                            Vec::new()
                        } else {
                            parse_stmts_until(reader, "while", next_id)?
                        };
                        Statement::new(id, StmtKind::While { condition, body })
                    }
                    "do" => {
                        let condition = attrs.get("expression").cloned().unwrap_or_default();
                        let body = if self_closing {
                            Vec::new()
                        } else {
                            parse_stmts_until(reader, "do", next_id)?
                        };
                        Statement::new(id, StmtKind::Do { condition, body })
                    }
                    "for" => {
                        let variable = attrs.get("variable").cloned().unwrap_or_default();
                        let start = attrs.get("start").cloned().unwrap_or_default();
                        let end = attrs.get("end").cloned().unwrap_or_default();
                        let direction = if attrs
                            .get("direction")
                            .is_some_and(|d| d.eq_ignore_ascii_case("dec"))
                        {
                            ForDirection::Decreasing
                        } else {
                            ForDirection::Increasing
                        };
                        let step = attrs.get("step").cloned().unwrap_or_else(|| "1".into());
                        let body = if self_closing {
                            Vec::new()
                        } else {
                            parse_stmts_until(reader, "for", next_id)?
                        };
                        Statement::new(
                            id,
                            StmtKind::For {
                                variable,
                                start,
                                end,
                                direction,
                                step,
                                body,
                            },
                        )
                    }
                    "call" => Statement::new(
                        id,
                        StmtKind::Call {
                            expression: attrs.get("expression").cloned().unwrap_or_default(),
                        },
                    ),
                    "comment" => Statement::new(
                        id,
                        StmtKind::Comment {
                            text: attrs.get("text").cloned().unwrap_or_default(),
                        },
                    ),
                    "breakpoint" => Statement::new(
                        id,
                        StmtKind::Breakpoint {
                            condition: attrs.get("expression").cloned().unwrap_or_default(),
                        },
                    ),
                    "forward" => Statement::new(
                        id,
                        StmtKind::TurtleForward {
                            distance: attrs.get("expression").cloned().unwrap_or_default(),
                            pen_down: !attrs
                                .get("pen")
                                .is_some_and(|s| s.eq_ignore_ascii_case("false")),
                        },
                    ),
                    "turn" => Statement::new(
                        id,
                        StmtKind::TurtleTurn {
                            angle: attrs.get("expression").cloned().unwrap_or_default(),
                            direction: if attrs
                                .get("rotate")
                                .is_some_and(|s| s.eq_ignore_ascii_case("left"))
                            {
                                TurnDirection::Left
                            } else {
                                TurnDirection::Right
                            },
                        },
                    ),
                    "home" => Statement::new(id, StmtKind::TurtleHome),
                    "open" => Statement::new(
                        id,
                        StmtKind::Open {
                            expression: attrs.get("expression").cloned().unwrap_or_default(),
                            mode: if attrs
                                .get("mode")
                                .is_some_and(|s| s.eq_ignore_ascii_case("write"))
                            {
                                FileMode::Write
                            } else {
                                FileMode::Read
                            },
                        },
                    ),
                    "read" => Statement::new(
                        id,
                        StmtKind::Read {
                            variable: attrs.get("variable").cloned().unwrap_or_default(),
                        },
                    ),
                    "write" => Statement::new(
                        id,
                        StmtKind::Write {
                            expression: attrs.get("expression").cloned().unwrap_or_default(),
                        },
                    ),
                    "close" => Statement::new(id, StmtKind::Close),
                    _ => {
                        *next_id -= 1;
                        continue;
                    }
                };
                out.push(stmt);
            }
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fprg_xml_round_trips_structured_program() {
        let mut p = Program::example_sum_loop();
        let if_id = p.alloc_id();
        let out_t = p.alloc_id();
        let out_f = p.alloc_id();
        p.functions[0].body.push(Statement::new(
            if_id,
            StmtKind::If {
                condition: "somma > 10".into(),
                true_branch: vec![Statement::new(
                    out_t,
                    StmtKind::Output {
                        expression: "\"Grande\"".into(),
                        newline: true,
                    },
                )],
                false_branch: vec![Statement::new(
                    out_f,
                    StmtKind::Output {
                        expression: "\"Piccolo\"".into(),
                        newline: false,
                    },
                )],
            },
        ));
        let xml = p.to_fprg_xml();
        let parsed = Program::from_fprg_xml(&xml).unwrap();
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].body.len(), p.functions[0].body.len());
        assert_eq!(parsed.metadata.name, "Somma dei primi N numeri");
    }

    #[test]
    fn all_builtin_examples_round_trip_xml() {
        let examples = [
            Program::example_even_odd(),
            Program::example_sum_loop(),
            Program::example_max_of_n(),
            Program::example_array_average(),
            Program::example_matrix_2d(),
            Program::example_turtle_star(),
        ];
        for ex in examples {
            let xml = ex.to_fprg_xml();
            let parsed = Program::from_fprg_xml(&xml)
                .unwrap_or_else(|e| panic!("Round-trip fallito per {}: {e}", ex.metadata.name));
            assert_eq!(parsed.metadata.name, ex.metadata.name);
            assert_eq!(parsed.count_statements(0), ex.count_statements(0));
        }
        // Verifica retrocompatibilità 100%: senza matrici, nessun attributo cols= o matrix= nell'XML
        let xml_1d = Program::example_array_average().to_fprg_xml();
        assert!(!xml_1d.contains("cols="));
        assert!(!xml_1d.contains("matrix="));
        // Con matrici, cols= è serializzato e ricaricato fedelmente
        let xml_2d = Program::example_matrix_2d().to_fprg_xml();
        assert!(xml_2d.contains("cols=\"3\""));
    }

    #[test]
    fn fprg_xml_round_trips_file_io_v3() {
        let mut p = Program::new();
        p.metadata.name = "File IO Test".into();
        p.functions[0].body = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Open {
                    expression: "\"dati.txt\"".into(),
                    mode: FileMode::Write,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Write {
                    expression: "\"riga 1\"".into(),
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::Close),
            Statement::new(
                p.alloc_id(),
                StmtKind::Open {
                    expression: "\"dati.txt\"".into(),
                    mode: FileMode::Read,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Read {
                    variable: "riga".into(),
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::Close),
        ];

        assert!(!p.functions[0].body[0].is_incomplete());
        assert!(!p.functions[0].body[2].is_incomplete());
        assert!(Statement::new(
            99,
            StmtKind::Open {
                expression: String::new(),
                mode: FileMode::Read,
            },
        )
        .is_incomplete());
        assert!(Statement::new(
            100,
            StmtKind::Read {
                variable: "  ".into(),
            },
        )
        .is_incomplete());
        assert!(Statement::new(
            101,
            StmtKind::Write {
                expression: String::new(),
            },
        )
        .is_incomplete());
        assert!(!Statement::new(102, StmtKind::Close).is_incomplete());

        let xml = p.to_fprg_xml();
        assert!(xml.contains("<open expression=\"&quot;dati.txt&quot;\" mode=\"write\"/>"));
        assert!(xml.contains("<write expression=\"&quot;riga 1&quot;\"/>"));
        assert!(xml.contains("<close/>"));
        assert!(xml.contains("<open expression=\"&quot;dati.txt&quot;\" mode=\"read\"/>"));
        assert!(xml.contains("<read variable=\"riga\"/>"));

        let parsed = Program::from_fprg_xml(&xml).expect("XML file I/O should parse");
        assert_eq!(parsed.functions[0].body.len(), 6);
        assert_eq!(
            parsed.functions[0].body[0].kind,
            StmtKind::Open {
                expression: "\"dati.txt\"".into(),
                mode: FileMode::Write,
            }
        );
        assert_eq!(
            parsed.functions[0].body[1].kind,
            StmtKind::Write {
                expression: "\"riga 1\"".into(),
            }
        );
        assert_eq!(parsed.functions[0].body[2].kind, StmtKind::Close);
        assert_eq!(
            parsed.functions[0].body[3].kind,
            StmtKind::Open {
                expression: "\"dati.txt\"".into(),
                mode: FileMode::Read,
            }
        );
        assert_eq!(
            parsed.functions[0].body[4].kind,
            StmtKind::Read {
                variable: "riga".into(),
            }
        );
        assert_eq!(parsed.functions[0].body[5].kind, StmtKind::Close);
    }
}
