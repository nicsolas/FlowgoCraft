use crate::model::{
    FileMode, ForDirection, Function, Program, Statement, StmtKind, TurnDirection, VarType,
};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::f64::consts::PI;
use std::sync::Arc;

/// Valore tipizzato a runtime di Flowgorithm.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Integer(i64),
    Real(f64),
    String(String),
    Boolean(bool),
    Array(VarType, Vec<Value>),
    Matrix(VarType, Vec<Vec<Value>>),
    Unassigned(VarType),
}

impl Value {
    pub fn var_type(&self) -> VarType {
        match self {
            Self::Integer(_) => VarType::Integer,
            Self::Real(_) => VarType::Real,
            Self::String(_) => VarType::String,
            Self::Boolean(_) => VarType::Boolean,
            Self::Array(t, _) => *t,
            Self::Matrix(t, _) => *t,
            Self::Unassigned(t) => *t,
        }
    }

    pub fn as_f64(&self) -> Result<f64, String> {
        match self {
            Self::Integer(n) => Ok(*n as f64),
            Self::Real(n) => Ok(*n),
            Self::Unassigned(_) => Err("Variabile non inizializzata.".into()),
            _ => Err("Atteso un valore numerico.".into()),
        }
    }

    pub fn as_i64(&self) -> Result<i64, String> {
        match self {
            Self::Integer(n) => Ok(*n),
            Self::Real(n) => Ok(n.trunc() as i64),
            Self::Unassigned(_) => Err("Variabile non inizializzata.".into()),
            _ => Err("Atteso un valore intero.".into()),
        }
    }

    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Self::Boolean(b) => Ok(*b),
            Self::Unassigned(_) => Err("Variabile booleana non inizializzata.".into()),
            _ => Err("Atteso un valore booleano (True/False).".into()),
        }
    }

    pub fn coerce_to(self, target: VarType) -> Result<Value, String> {
        match (target, self) {
            (VarType::Integer, Value::Integer(n)) => Ok(Value::Integer(n)),
            (VarType::Integer, Value::Real(r)) => Ok(Value::Integer(r.trunc() as i64)),
            (VarType::Real, Value::Real(r)) => Ok(Value::Real(r)),
            (VarType::Real, Value::Integer(n)) => Ok(Value::Real(n as f64)),
            (VarType::String, Value::String(s)) => Ok(Value::String(s)),
            (VarType::String, other) => Ok(Value::String(other.display_string())),
            (VarType::Boolean, Value::Boolean(b)) => Ok(Value::Boolean(b)),
            (t, other) => Err(format!(
                "Tipo non compatibile: atteso {}, trovato {}.",
                t.label_it(),
                other.var_type().label_it()
            )),
        }
    }

    pub fn parse_input(target: VarType, raw: &str) -> Result<Value, String> {
        let trimmed = raw.trim();
        match target {
            VarType::Integer => trimmed
                .parse::<i64>()
                .map(Value::Integer)
                .map_err(|_| "Inserisci un numero intero valido (es. 42).".into()),
            VarType::Real => trimmed
                .replace(',', ".")
                .parse::<f64>()
                .map(Value::Real)
                .map_err(|_| "Inserisci un numero reale valido (es. 3.14).".into()),
            VarType::String => Ok(Value::String(raw.to_string())),
            VarType::Boolean => match trimmed.to_ascii_lowercase().as_str() {
                "true" | "vero" | "si" | "sì" | "1" => Ok(Value::Boolean(true)),
                "false" | "falso" | "no" | "0" => Ok(Value::Boolean(false)),
                _ => Err("Inserisci 'true'/'vero' oppure 'false'/'falso'.".into()),
            },
        }
    }

    pub fn display_string(&self) -> String {
        match self {
            Self::Integer(n) => n.to_string(),
            Self::Real(r) => {
                if r.fract() == 0.0 && r.is_finite() && r.abs() < 1e15 {
                    format!("{r:.1}")
                } else {
                    format!("{r}")
                }
            }
            Self::String(s) => s.clone(),
            Self::Boolean(b) => {
                if *b {
                    "true".into()
                } else {
                    "false".into()
                }
            }
            Self::Array(_, items) => {
                let inner: Vec<String> = items.iter().map(|v| v.display_string()).collect();
                format!("[{}]", inner.join(", "))
            }
            Self::Matrix(_, rows) => {
                let r_str: Vec<String> = rows
                    .iter()
                    .map(|row| {
                        let inner: Vec<String> = row.iter().map(|v| v.display_string()).collect();
                        format!("[{}]", inner.join(", "))
                    })
                    .collect();
                format!("[{}]", r_str.join(", "))
            }
            Self::Unassigned(_) => "(non assegnata)".into(),
        }
    }
}

/// Variabile registrata in uno stack frame (case-insensitive per lookup, preserva il nome originale).
#[derive(Clone, Debug)]
pub struct VarEntry {
    pub display_name: String,
    pub var_type: VarType,
    pub value: Value,
}

#[derive(Clone, Debug)]
pub struct StackFrame {
    pub func_name: String,
    pub func_idx: usize,
    /// Chiave: nome in minuscolo.
    pub vars: HashMap<String, VarEntry>,
    pub var_order: Vec<String>,
}

impl StackFrame {
    pub fn new(func_name: String, func_idx: usize) -> Self {
        Self {
            func_name,
            func_idx,
            vars: HashMap::new(),
            var_order: Vec::new(),
        }
    }

    pub fn declare(&mut self, name: &str, var_type: VarType, value: Value) {
        let key = name.to_ascii_lowercase();
        if !self.vars.contains_key(&key) {
            self.var_order.push(key.clone());
        }
        self.vars.insert(
            key,
            VarEntry {
                display_name: name.to_string(),
                var_type,
                value,
            },
        );
    }

    pub fn get(&self, name: &str) -> Option<&VarEntry> {
        self.vars.get(&name.to_ascii_lowercase())
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut VarEntry> {
        self.vars.get_mut(&name.to_ascii_lowercase())
    }
}

/// Segmento disegnato dalla Tartaruga.
#[derive(Clone, Debug, PartialEq)]
pub struct TurtleSegment {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

/// Stato della Grafica Tartaruga (Manuale pp. 29-30, 54-55).
#[derive(Clone, Debug)]
pub struct TurtleState {
    pub x: f64,
    pub y: f64,
    /// Angolo in gradi (90° = verso l'alto, come da manuale p. 29/54).
    pub angle_deg: f64,
    pub segments: Vec<TurtleSegment>,
    pub used: bool,
}

impl Default for TurtleState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            angle_deg: 90.0,
            segments: Vec::new(),
            used: false,
        }
    }
}

impl TurtleState {
    pub fn home(&mut self) {
        self.x = 0.0;
        self.y = 0.0;
        self.angle_deg = 90.0;
        self.used = true;
    }

    pub fn forward(&mut self, dist: f64, pen_down: bool) {
        let rad = self.angle_deg.to_radians();
        let nx = (self.x + dist * rad.cos()).clamp(-1_000_000.0, 1_000_000.0);
        let ny = (self.y + dist * rad.sin()).clamp(-1_000_000.0, 1_000_000.0);
        if pen_down {
            if self.segments.len() >= 25_000 {
                self.segments.remove(0);
            }
            self.segments.push(TurtleSegment {
                x1: self.x,
                y1: self.y,
                x2: nx,
                y2: ny,
            });
        }
        self.x = nx;
        self.y = ny;
        self.used = true;
    }

    pub fn turn(&mut self, angle: f64, dir: TurnDirection) {
        match dir {
            TurnDirection::Right => self.angle_deg -= angle,
            TurnDirection::Left => self.angle_deg += angle,
        }
        self.used = true;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleKind {
    Output,
    Input,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleEntry {
    pub kind: ConsoleKind,
    pub text: String,
    pub finished_line: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetIndex {
    Scalar,
    Array1D(usize),
    Matrix2D(usize, usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingInput {
    pub var_name: String,
    pub index: TargetIndex,
    pub var_type: VarType,
}

/// Blocco di controllo nello stack di esecuzione dell'interprete passo-passo.
#[derive(Clone, Debug)]
enum ExecFrame {
    Block {
        stmts: Arc<[Statement]>,
        next_idx: usize,
    },
    While {
        stmt_id: usize,
        condition: String,
        body: Arc<[Statement]>,
    },
    Do {
        stmt_id: usize,
        condition: String,
        body: Arc<[Statement]>,
        first_run: bool,
    },
    For {
        stmt_id: usize,
        variable: String,
        end_val: i64,
        direction: ForDirection,
        step_val: i64,
        body: Arc<[Statement]>,
        initialized: bool,
        start_expr: String,
        end_expr: String,
        step_expr: String,
    },
    FunctionCall {
        func_idx: usize,
        return_var: String,
        return_type: Option<VarType>,
        /// Se presente, assegna il risultato della funzione a questa variabile del chiamante
        assign_target: Option<(String, TargetIndex)>,
        body_pushed: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepResult {
    Continue,
    WaitingInput,
    BreakpointHit(usize),
    Finished,
    Error(String),
}

/// Riga della Tabella di Traccia (Trace Table) registrata durante l'esecuzione.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceRow {
    pub step: usize,
    pub stmt_text: String,
    pub vars: Vec<(String, String)>,
    pub output: String,
}

/// Istantanea di uno stack frame per la visualizzazione live dello stack di chiamate.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackFrameSnapshot {
    pub function_name: String,
    pub depth: usize,
    /// Variabili locali del frame: `(nome, etichetta_tipo, valore_formattato)`.
    pub locals: Vec<(String, String, String)>,
}

/// Stato del file virtuale correntemente aperto (`Open` / `Read` / `Write` / `Close`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct OpenFileState {
    name: String,
    mode: FileMode,
    read_lines: Vec<String>,
    read_cursor: usize,
}

/// Capacità predefinita del buffer circolare di cronologia per Time-Travel Debugging ("Passo indietro").
pub const DEFAULT_HISTORY_CAPACITY: usize = 300;

/// Istantanea leggera dello stato osservabile dell'interprete registrata prima di ogni transizione.
/// Non include mai il buffer `history` stesso per evitare copie ricorsive o crescita quadratica.
#[derive(Clone, Debug)]
struct InterpreterSnapshot {
    call_stack: Vec<StackFrame>,
    exec_stack: Vec<ExecFrame>,
    console_len: usize,
    /// Se l'ultima voce in console era un `Output` non ancora terminato da newline, conserva il
    /// suo contenuto precedente per ripristinare eventuali concatenazioni in-place.
    console_last_unfinished: Option<ConsoleEntry>,
    turtle_x: f64,
    turtle_y: f64,
    turtle_angle_deg: f64,
    turtle_used: bool,
    turtle_segments_len: usize,
    /// Se il passo ha superato il limite di 25.000 segmenti espellendo `segments[0]`, conserva il
    /// segmento rimosso per poterlo reinserire in testa su `step_back()`.
    turtle_evicted_front: Option<TurtleSegment>,
    current_stmt_id: Option<usize>,
    current_func_idx: usize,
    pending_input: Option<PendingInput>,
    steps: usize,
    finished: bool,
    error: Option<String>,
    last_written: Option<(String, TargetIndex)>,
    trace_len: usize,
    rng_state: u64,
    sync_call_depth: usize,
    virtual_files: BTreeMap<String, String>,
    open_file: Option<OpenFileState>,
}

/// Interprete passo-passo completo di Flowgorithm.
pub struct Interpreter {
    pub call_stack: Vec<StackFrame>,
    exec_stack: Vec<ExecFrame>,
    pub console: Vec<ConsoleEntry>,
    pub turtle: TurtleState,
    pub current_stmt_id: Option<usize>,
    pub current_func_idx: usize,
    pub pending_input: Option<PendingInput>,
    pub steps: usize,
    pub finished: bool,
    pub error: Option<String>,
    /// Ultima variabile / cella di array o matrice modificata (per evidenziazione nella UI).
    pub last_written: Option<(String, TargetIndex)>,
    /// Tabella di Traccia automatica passo-passo (max 2.000 righe).
    pub trace_log: Vec<TraceRow>,
    rng_state: u64,
    sync_call_depth: usize,
    virtual_files: BTreeMap<String, String>,
    open_file: Option<OpenFileState>,
    history: VecDeque<InterpreterSnapshot>,
    history_capacity: usize,
}

fn rng_seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now().to_bits() ^ 0x5EED_CAFE_1234_5678
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5EED_CAFE_1234_5678)
    }
}

impl Interpreter {
    pub fn start(program: &Program) -> Self {
        Self::start_with_history_capacity(program, DEFAULT_HISTORY_CAPACITY)
    }

    /// Avvia l'interprete senza registrare la cronologia di Time-Travel Debugging
    /// (utile per esecuzioni headless veloci o sotto-chiamate sincrone in espressioni).
    pub fn start_without_history(program: &Program) -> Self {
        Self::start_with_history_capacity(program, 0)
    }

    /// Avvia l'interprete con un buffer circolare di cronologia di capacità massima configurabile.
    pub fn start_with_history_capacity(program: &Program, history_capacity: usize) -> Self {
        let main_body: Arc<[Statement]> = program
            .functions
            .first()
            .map(|f| Arc::from(f.body.as_slice()))
            .unwrap_or_else(|| Arc::from([]));
        let main_name = program
            .functions
            .first()
            .map(|f| f.name.clone())
            .unwrap_or_else(|| "Main".into());
        let seed = rng_seed();
        Self {
            call_stack: vec![StackFrame::new(main_name, 0)],
            exec_stack: vec![ExecFrame::Block {
                stmts: main_body,
                next_idx: 0,
            }],
            console: Vec::new(),
            turtle: TurtleState::default(),
            current_stmt_id: None,
            current_func_idx: 0,
            pending_input: None,
            steps: 0,
            finished: false,
            error: None,
            last_written: None,
            trace_log: Vec::new(),
            rng_state: seed ^ 0x9E37_79B9_7F4A_7C15,
            sync_call_depth: 0,
            virtual_files: BTreeMap::new(),
            open_file: None,
            history: VecDeque::with_capacity(history_capacity.min(64)),
            history_capacity,
        }
    }

    /// Restituisce una copia ordinata `(nome_file, contenuto)` del filesystem virtuale in memoria.
    pub fn virtual_files_snapshot(&self) -> Vec<(String, String)> {
        self.virtual_files
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Inserisce o aggiorna un file nel filesystem virtuale in memoria (utile per test e precaricamento input).
    pub fn set_virtual_file(&mut self, name: String, content: String) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            self.virtual_files.insert(trimmed.to_string(), content);
        }
    }

    /// Restituisce `true` se è disponibile almeno uno stato precedente a cui tornare indietro.
    #[allow(dead_code)]
    pub fn can_step_back(&self) -> bool {
        !self.history.is_empty()
    }

    /// Numero di snapshot attualmente presenti nel buffer circolare di cronologia.
    #[allow(dead_code)]
    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    /// Ripristina lo snapshot di esecuzione immediatamente precedente (Time-Travel Debugging).
    /// Restituisce `true` se il ripristino è avvenuto, `false` se la cronologia è vuota.
    /// Non aggiunge alcuna nuova voce alla cronologia.
    #[allow(dead_code)]
    pub fn step_back(&mut self) -> bool {
        let Some(snap) = self.history.pop_back() else {
            return false;
        };
        self.call_stack = snap.call_stack;
        self.exec_stack = snap.exec_stack;
        self.console.truncate(snap.console_len);
        if let Some(prev_last) = snap.console_last_unfinished {
            if snap.console_len > 0 && self.console.len() == snap.console_len {
                if let Some(last) = self.console.last_mut() {
                    *last = prev_last;
                }
            }
        }
        self.turtle.x = snap.turtle_x;
        self.turtle.y = snap.turtle_y;
        self.turtle.angle_deg = snap.turtle_angle_deg;
        self.turtle.used = snap.turtle_used;
        if let Some(evicted_front) = snap.turtle_evicted_front {
            self.turtle.segments.pop();
            self.turtle.segments.insert(0, evicted_front);
        } else {
            self.turtle.segments.truncate(snap.turtle_segments_len);
        }
        self.current_stmt_id = snap.current_stmt_id;
        self.current_func_idx = snap.current_func_idx;
        self.pending_input = snap.pending_input;
        self.steps = snap.steps;
        self.finished = snap.finished;
        self.error = snap.error;
        self.last_written = snap.last_written;
        self.trace_log.truncate(snap.trace_len);
        self.rng_state = snap.rng_state;
        self.sync_call_depth = snap.sync_call_depth;
        self.virtual_files = snap.virtual_files;
        self.open_file = snap.open_file;
        true
    }

    fn capture_snapshot(&self) -> Option<InterpreterSnapshot> {
        if self.history_capacity == 0 {
            return None;
        }
        let console_last_unfinished = self
            .console
            .last()
            .filter(|e| e.kind == ConsoleKind::Output && !e.finished_line)
            .cloned();
        Some(InterpreterSnapshot {
            call_stack: self.call_stack.clone(),
            exec_stack: self.exec_stack.clone(),
            console_len: self.console.len(),
            console_last_unfinished,
            turtle_x: self.turtle.x,
            turtle_y: self.turtle.y,
            turtle_angle_deg: self.turtle.angle_deg,
            turtle_used: self.turtle.used,
            turtle_segments_len: self.turtle.segments.len(),
            turtle_evicted_front: None,
            current_stmt_id: self.current_stmt_id,
            current_func_idx: self.current_func_idx,
            pending_input: self.pending_input.clone(),
            steps: self.steps,
            finished: self.finished,
            error: self.error.clone(),
            last_written: self.last_written.clone(),
            trace_len: self.trace_log.len(),
            rng_state: self.rng_state,
            sync_call_depth: self.sync_call_depth,
            virtual_files: self.virtual_files.clone(),
            open_file: self.open_file.clone(),
        })
    }

    fn commit_history_snapshot(&mut self, snap: InterpreterSnapshot) {
        if self.history_capacity == 0 {
            return;
        }
        while self.history.len() >= self.history_capacity {
            self.history.pop_front();
        }
        self.history.push_back(snap);
    }

    fn push_history_snapshot(&mut self) {
        if let Some(snap) = self.capture_snapshot() {
            self.commit_history_snapshot(snap);
        }
    }

    /// Restituisce un'istantanea dello stack di chiamate dal basso (`Main`, depth 0)
    /// verso l'alto (frame attivo corrente), con le variabili locali di ogni frame.
    #[allow(dead_code)]
    pub fn call_stack_snapshot(&self) -> Vec<StackFrameSnapshot> {
        self.call_stack
            .iter()
            .enumerate()
            .map(|(depth, frame)| {
                let locals = frame
                    .var_order
                    .iter()
                    .filter_map(|key| {
                        let entry = frame.vars.get(key)?;
                        let type_label = match &entry.value {
                            Value::Array(_, items) => {
                                format!("{}[{}]", entry.var_type.label_it(), items.len())
                            }
                            Value::Matrix(_, grid) => {
                                let rows = grid.len();
                                let cols = grid.first().map_or(0, Vec::len);
                                format!("{}[{}][{}]", entry.var_type.label_it(), rows, cols)
                            }
                            _ => entry.var_type.label_it().to_string(),
                        };
                        Some((
                            entry.display_name.clone(),
                            type_label,
                            entry.value.display_string(),
                        ))
                    })
                    .collect();
                StackFrameSnapshot {
                    function_name: frame.func_name.clone(),
                    depth,
                    locals,
                }
            })
            .collect()
    }

    fn record_trace(&mut self, stmt_text: String, output: String) {
        if self.trace_log.len() >= 2_000 {
            return;
        }
        let mut vars = Vec::new();
        if let Some(frame) = self.call_stack.last() {
            for key in &frame.var_order {
                if let Some(entry) = frame.vars.get(key) {
                    let summary = match &entry.value {
                        Value::Array(_, items) => format!("[{} elem.]", items.len()),
                        Value::Matrix(_, grid) => {
                            let r = grid.len();
                            let c = grid.first().map_or(0, Vec::len);
                            format!("[{r}×{c}]")
                        }
                        Value::Unassigned(_) => "—".into(),
                        other => other.display_string(),
                    };
                    vars.push((entry.display_name.clone(), summary));
                }
            }
        }
        self.trace_log.push(TraceRow {
            step: self.steps,
            stmt_text,
            vars,
            output,
        });
    }

    /// Esporta la Tabella di Traccia in formato CSV (pronto per Excel / Google Fogli).
    pub fn trace_to_csv(&self) -> String {
        let mut var_cols: Vec<String> = Vec::new();
        for row in &self.trace_log {
            for (name, _) in &row.vars {
                if !var_cols.iter().any(|c| c.eq_ignore_ascii_case(name)) {
                    var_cols.push(name.clone());
                }
            }
        }
        let csv_cell = |s: &str| -> String {
            if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains(';') {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        };
        let mut out = String::new();
        let mut header = vec!["Passo".to_string(), "Istruzione".to_string()];
        header.extend(var_cols.iter().cloned());
        header.push("Output".to_string());
        out.push_str(
            &header
                .iter()
                .map(|h| csv_cell(h))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');

        for row in &self.trace_log {
            let mut cells = vec![row.step.to_string(), row.stmt_text.clone()];
            for col in &var_cols {
                let val = row
                    .vars
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(col))
                    .map(|(_, v)| v.as_str())
                    .unwrap_or("");
                cells.push(val.to_string());
            }
            cells.push(row.output.clone());
            out.push_str(
                &cells
                    .iter()
                    .map(|c| csv_cell(c))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            out.push('\n');
        }
        out
    }

    fn next_random(&mut self, n: i64) -> Result<i64, String> {
        if n <= 0 {
            return Err("Random(n) richiede n > 0.".into());
        }
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        Ok((v % (n as u64)) as i64)
    }

    pub fn submit_input(&mut self, raw: &str) -> Result<(), String> {
        let Some(req) = self.pending_input.clone() else {
            return Ok(());
        };
        let val = Value::parse_input(req.var_type, raw)?;
        let pre_snapshot = self.capture_snapshot();
        let frame = self
            .call_stack
            .last_mut()
            .ok_or("Nessuno stack frame attivo.")?;
        match req.index {
            TargetIndex::Array1D(idx) => {
                let entry = frame
                    .get_mut(&req.var_name)
                    .ok_or_else(|| format!("Array '{}' non dichiarato.", req.var_name))?;
                if let Value::Array(vt, ref mut arr) = entry.value {
                    if idx >= arr.len() {
                        return Err(format!(
                            "Indice array {} fuori intervallo (dimensione {}).",
                            idx,
                            arr.len()
                        ));
                    }
                    arr[idx] = val.coerce_to(vt)?;
                } else {
                    return Err(format!("'{}' non è un array.", req.var_name));
                }
            }
            TargetIndex::Matrix2D(r, c) => {
                let entry = frame
                    .get_mut(&req.var_name)
                    .ok_or_else(|| format!("Matrice '{}' non dichiarata.", req.var_name))?;
                if let Value::Matrix(vt, ref mut grid) = entry.value {
                    let rows = grid.len();
                    let cols = grid.first().map_or(0, Vec::len);
                    if r >= rows || c >= cols {
                        return Err(format!(
                            "Indice matrice [{r}][{c}] fuori intervallo (dimensioni {rows}×{cols})."
                        ));
                    }
                    grid[r][c] = val.coerce_to(vt)?;
                } else {
                    return Err(format!("'{}' non è una matrice 2D.", req.var_name));
                }
            }
            TargetIndex::Scalar => {
                if let Some(entry) = frame.get_mut(&req.var_name) {
                    let vt = entry.var_type;
                    entry.value = val.coerce_to(vt)?;
                } else {
                    frame.declare(&req.var_name, req.var_type, val);
                }
            }
        }
        self.last_written = Some((req.var_name.to_ascii_lowercase(), req.index.clone()));
        let target_label = match &req.index {
            TargetIndex::Scalar => req.var_name.clone(),
            TargetIndex::Array1D(i) => format!("{}[{i}]", req.var_name),
            TargetIndex::Matrix2D(r, c) => format!("{}[{r}][{c}]", req.var_name),
        };
        let input_txt = raw.trim().to_string();
        self.record_trace(format!("Leggi {target_label} ← {input_txt}"), String::new());
        self.console.push(ConsoleEntry {
            kind: ConsoleKind::Input,
            text: input_txt,
            finished_line: true,
        });
        self.pending_input = None;
        if let Some(snap) = pre_snapshot {
            self.commit_history_snapshot(snap);
        }
        Ok(())
    }

    pub fn step(&mut self, program: &Program) -> StepResult {
        if self.finished {
            return StepResult::Finished;
        }
        if self.pending_input.is_some() {
            return StepResult::WaitingInput;
        }
        self.push_history_snapshot();
        self.steps += 1;
        if self.steps > 100_000 {
            let msg = "Esecuzione interrotta dopo 100.000 passaggi: possibile ciclo infinito."
                .to_string();
            self.fail(msg.clone());
            return StepResult::Error(msg);
        }
        if self.call_stack.len() + self.sync_call_depth > 256 {
            let msg = "Errore di Stack Overflow: troppe chiamate ricorsive annidate.".to_string();
            self.fail(msg.clone());
            return StepResult::Error(msg);
        }

        loop {
            let Some(top) = self.exec_stack.pop() else {
                self.finished = true;
                self.current_stmt_id = None;
                return StepResult::Finished;
            };

            match top {
                ExecFrame::Block { stmts, next_idx } => {
                    if next_idx >= stmts.len() {
                        continue;
                    }
                    let stmt = stmts[next_idx].clone();
                    if next_idx + 1 < stmts.len() {
                        self.exec_stack.push(ExecFrame::Block {
                            stmts,
                            next_idx: next_idx + 1,
                        });
                    }
                    self.current_stmt_id = Some(stmt.id);
                    if let Some(frame) = self.call_stack.last() {
                        self.current_func_idx = frame.func_idx;
                    }
                    return self.execute_statement(&stmt, program);
                }
                ExecFrame::While {
                    stmt_id,
                    condition,
                    body,
                } => {
                    self.current_stmt_id = Some(stmt_id);
                    match self
                        .eval_expr(&condition, program)
                        .and_then(|v| v.as_bool())
                    {
                        Ok(true) => {
                            self.exec_stack.push(ExecFrame::While {
                                stmt_id,
                                condition,
                                body: Arc::clone(&body),
                            });
                            self.exec_stack.push(ExecFrame::Block {
                                stmts: body,
                                next_idx: 0,
                            });
                            return StepResult::Continue;
                        }
                        Ok(false) => {
                            return StepResult::Continue;
                        }
                        Err(e) => {
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                    }
                }
                ExecFrame::Do {
                    stmt_id,
                    condition,
                    body,
                    first_run,
                } => {
                    if first_run {
                        self.exec_stack.push(ExecFrame::Do {
                            stmt_id,
                            condition,
                            body: Arc::clone(&body),
                            first_run: false,
                        });
                        self.exec_stack.push(ExecFrame::Block {
                            stmts: body,
                            next_idx: 0,
                        });
                        continue;
                    }
                    self.current_stmt_id = Some(stmt_id);
                    match self
                        .eval_expr(&condition, program)
                        .and_then(|v| v.as_bool())
                    {
                        Ok(true) => {
                            self.exec_stack.push(ExecFrame::Do {
                                stmt_id,
                                condition,
                                body: Arc::clone(&body),
                                first_run: false,
                            });
                            self.exec_stack.push(ExecFrame::Block {
                                stmts: body,
                                next_idx: 0,
                            });
                            return StepResult::Continue;
                        }
                        Ok(false) => {
                            return StepResult::Continue;
                        }
                        Err(e) => {
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                    }
                }
                ExecFrame::For {
                    stmt_id,
                    variable,
                    mut end_val,
                    direction,
                    mut step_val,
                    body,
                    initialized,
                    start_expr,
                    end_expr,
                    step_expr,
                } => {
                    self.current_stmt_id = Some(stmt_id);
                    let cur_val = if !initialized {
                        let s = match self
                            .eval_expr(&start_expr, program)
                            .and_then(|v| v.as_i64())
                        {
                            Ok(v) => v,
                            Err(e) => {
                                self.fail(e.clone());
                                return StepResult::Error(e);
                            }
                        };
                        end_val = match self.eval_expr(&end_expr, program).and_then(|v| v.as_i64())
                        {
                            Ok(v) => v,
                            Err(e) => {
                                self.fail(e.clone());
                                return StepResult::Error(e);
                            }
                        };
                        step_val = if step_expr.trim().is_empty() {
                            1
                        } else {
                            match self.eval_expr(&step_expr, program).and_then(|v| v.as_i64()) {
                                Ok(v) if v > 0 => v,
                                Ok(_) => {
                                    let e =
                                        "Il passo del ciclo Per deve essere positivo.".to_string();
                                    self.fail(e.clone());
                                    return StepResult::Error(e);
                                }
                                Err(e) => {
                                    self.fail(e.clone());
                                    return StepResult::Error(e);
                                }
                            }
                        };
                        if let Err(e) = self.assign_scalar(&variable, Value::Integer(s)) {
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                        s
                    } else {
                        let prev = self
                            .call_stack
                            .last()
                            .and_then(|f| f.get(&variable))
                            .and_then(|e| e.value.as_i64().ok())
                            .unwrap_or(0);
                        let next = match direction {
                            ForDirection::Increasing => prev + step_val,
                            ForDirection::Decreasing => prev - step_val,
                        };
                        if let Err(e) = self.assign_scalar(&variable, Value::Integer(next)) {
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                        next
                    };

                    let keep_going = match direction {
                        ForDirection::Increasing => cur_val <= end_val,
                        ForDirection::Decreasing => cur_val >= end_val,
                    };
                    if keep_going {
                        self.exec_stack.push(ExecFrame::For {
                            stmt_id,
                            variable,
                            end_val,
                            direction,
                            step_val,
                            body: Arc::clone(&body),
                            initialized: true,
                            start_expr,
                            end_expr,
                            step_expr,
                        });
                        self.exec_stack.push(ExecFrame::Block {
                            stmts: body,
                            next_idx: 0,
                        });
                    }
                    return StepResult::Continue;
                }
                ExecFrame::FunctionCall {
                    func_idx,
                    return_var,
                    return_type,
                    assign_target,
                    body_pushed,
                } => {
                    if !body_pushed {
                        let body: Arc<[Statement]> = program
                            .functions
                            .get(func_idx)
                            .map(|f| Arc::from(f.body.as_slice()))
                            .unwrap_or_else(|| Arc::from([]));
                        self.current_func_idx = func_idx;
                        self.exec_stack.push(ExecFrame::FunctionCall {
                            func_idx,
                            return_var,
                            return_type,
                            assign_target,
                            body_pushed: true,
                        });
                        self.exec_stack.push(ExecFrame::Block {
                            stmts: body,
                            next_idx: 0,
                        });
                        continue;
                    } else {
                        // Funzione terminata: pop frame e restituisci eventuale valore
                        let finished_frame = self.call_stack.pop();
                        if let Some(caller) = self.call_stack.last() {
                            self.current_func_idx = caller.func_idx;
                        }
                        if let (Some(rt), Some((target_var, target_idx))) =
                            (return_type, assign_target)
                        {
                            let ret_val = finished_frame
                                .as_ref()
                                .and_then(|f| f.get(&return_var))
                                .map(|e| e.value.clone())
                                .unwrap_or(Value::Unassigned(rt));
                            if let Err(e) = self.assign_target(&target_var, target_idx, ret_val) {
                                self.fail(e.clone());
                                return StepResult::Error(e);
                            }
                        }
                        continue;
                    }
                }
            }
        }
    }

    fn execute_statement(&mut self, stmt: &Statement, program: &Program) -> StepResult {
        match &stmt.kind {
            StmtKind::Comment { .. } => StepResult::Continue,
            StmtKind::Breakpoint { condition } => {
                if condition.trim().is_empty() {
                    return StepResult::BreakpointHit(stmt.id);
                }
                match self.eval_expr(condition, program).and_then(|v| v.as_bool()) {
                    Ok(true) => StepResult::BreakpointHit(stmt.id),
                    Ok(false) => StepResult::Continue,
                    Err(e) => {
                        self.fail(e.clone());
                        StepResult::Error(e)
                    }
                }
            }
            StmtKind::Declare {
                names,
                var_type,
                is_array,
                array_size,
                array_cols,
            } => {
                if names.is_empty() {
                    let e = "Dichiarazione incompleta: inserisci almeno un nome di variabile."
                        .to_string();
                    self.fail(e.clone());
                    return StepResult::Error(e);
                }
                let arr_dims: Option<(usize, Option<usize>)> = if *is_array {
                    let rows = match self.eval_expr(array_size, program).and_then(|v| v.as_i64()) {
                        Ok(n) if n > 0 && n <= 100_000 => n as usize,
                        Ok(_) => {
                            let e =
                                "La dimensione dell'array deve essere tra 1 e 100.000.".to_string();
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                        Err(e) => {
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                    };
                    if !array_cols.trim().is_empty() {
                        let cols = match self
                            .eval_expr(array_cols, program)
                            .and_then(|v| v.as_i64())
                        {
                            Ok(n) if n > 0 && n <= 100_000 => n as usize,
                            Ok(_) => {
                                let e = "Il numero di colonne della matrice deve essere tra 1 e 100.000.".to_string();
                                self.fail(e.clone());
                                return StepResult::Error(e);
                            }
                            Err(e) => {
                                self.fail(e.clone());
                                return StepResult::Error(e);
                            }
                        };
                        if rows.saturating_mul(cols) > 100_000 {
                            let e =
                                "La matrice supera il limite massimo di 100.000 celle.".to_string();
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                        Some((rows, Some(cols)))
                    } else {
                        Some((rows, None))
                    }
                } else {
                    None
                };
                if let Some(frame) = self.call_stack.last_mut() {
                    for name in names {
                        let clean = name.trim();
                        if clean.is_empty() {
                            continue;
                        }
                        let val = match arr_dims {
                            Some((rows, Some(cols))) => Value::Matrix(
                                *var_type,
                                vec![vec![Value::Unassigned(*var_type); cols]; rows],
                            ),
                            Some((len, None)) => {
                                Value::Array(*var_type, vec![Value::Unassigned(*var_type); len])
                            }
                            None => Value::Unassigned(*var_type),
                        };
                        frame.declare(clean, *var_type, val);
                    }
                }
                StepResult::Continue
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                let (var_name, idx_exprs) = match parse_target(variable) {
                    Ok(v) => v,
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                let idx = match self.eval_target_index(&idx_exprs, program) {
                    Ok(i) => i,
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                // Supporto chiamata diretta a funzione utente come RHS (es. y = Doppio(x))
                if let Some((fname, args)) = parse_direct_call(expression) {
                    if let Some(fidx) = program
                        .functions
                        .iter()
                        .position(|f| f.name.eq_ignore_ascii_case(&fname))
                    {
                        match self.push_user_function(program, fidx, &args, Some((var_name, idx))) {
                            Ok(()) => return StepResult::Continue,
                            Err(e) => {
                                self.fail(e.clone());
                                return StepResult::Error(e);
                            }
                        }
                    }
                }
                match self.eval_expr(expression, program) {
                    Ok(val) => {
                        let val_str = val.display_string();
                        if let Err(e) = self.assign_target(&var_name, idx.clone(), val) {
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        }
                        let lbl = match idx {
                            TargetIndex::Scalar => var_name,
                            TargetIndex::Array1D(i) => format!("{var_name}[{i}]"),
                            TargetIndex::Matrix2D(r, c) => format!("{var_name}[{r}][{c}]"),
                        };
                        self.record_trace(format!("{lbl} = {val_str}"), String::new());
                        StepResult::Continue
                    }
                    Err(e) => {
                        self.fail(e.clone());
                        StepResult::Error(e)
                    }
                }
            }
            StmtKind::Input { variable } => {
                let (var_name, idx_exprs) = match parse_target(variable) {
                    Ok(v) => v,
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                let idx = match self.eval_target_index(&idx_exprs, program) {
                    Ok(i) => i,
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                let var_type = self
                    .call_stack
                    .last()
                    .and_then(|f| f.get(&var_name))
                    .map(|e| e.var_type)
                    .unwrap_or(VarType::Real);
                self.pending_input = Some(PendingInput {
                    var_name,
                    index: idx,
                    var_type,
                });
                StepResult::WaitingInput
            }
            StmtKind::Output {
                expression,
                newline,
            } => match self.eval_expr(expression, program) {
                Ok(val) => {
                    let text = val.display_string();
                    self.record_trace(format!("Scrivi {}", expression.trim()), text.clone());
                    if let Some(last) = self.console.last_mut() {
                        if last.kind == ConsoleKind::Output && !last.finished_line {
                            last.text.push_str(&text);
                            last.finished_line = *newline;
                            return StepResult::Continue;
                        }
                    }
                    self.console.push(ConsoleEntry {
                        kind: ConsoleKind::Output,
                        text,
                        finished_line: *newline,
                    });
                    StepResult::Continue
                }
                Err(e) => {
                    self.fail(e.clone());
                    StepResult::Error(e)
                }
            },
            StmtKind::If {
                condition,
                true_branch,
                false_branch,
            } => match self.eval_expr(condition, program).and_then(|v| v.as_bool()) {
                Ok(true) => {
                    if !true_branch.is_empty() {
                        self.exec_stack.push(ExecFrame::Block {
                            stmts: Arc::from(true_branch.as_slice()),
                            next_idx: 0,
                        });
                    }
                    StepResult::Continue
                }
                Ok(false) => {
                    if !false_branch.is_empty() {
                        self.exec_stack.push(ExecFrame::Block {
                            stmts: Arc::from(false_branch.as_slice()),
                            next_idx: 0,
                        });
                    }
                    StepResult::Continue
                }
                Err(e) => {
                    self.fail(e.clone());
                    StepResult::Error(e)
                }
            },
            StmtKind::While { condition, body } => {
                self.exec_stack.push(ExecFrame::While {
                    stmt_id: stmt.id,
                    condition: condition.clone(),
                    body: Arc::from(body.as_slice()),
                });
                StepResult::Continue
            }
            StmtKind::Do { condition, body } => {
                self.exec_stack.push(ExecFrame::Do {
                    stmt_id: stmt.id,
                    condition: condition.clone(),
                    body: Arc::from(body.as_slice()),
                    first_run: true,
                });
                StepResult::Continue
            }
            StmtKind::For {
                variable,
                start,
                end,
                direction,
                step,
                body,
            } => {
                self.exec_stack.push(ExecFrame::For {
                    stmt_id: stmt.id,
                    variable: variable.clone(),
                    end_val: 0,
                    direction: *direction,
                    step_val: 1,
                    body: Arc::from(body.as_slice()),
                    initialized: false,
                    start_expr: start.clone(),
                    end_expr: end.clone(),
                    step_expr: step.clone(),
                });
                StepResult::Continue
            }
            StmtKind::Call { expression } => {
                let Some((fname, args)) = parse_direct_call(expression) else {
                    let e = format!(
                        "Chiamata non valida: '{}'. Usa NomeFunzione(arg1, ...).",
                        expression
                    );
                    self.fail(e.clone());
                    return StepResult::Error(e);
                };
                let Some(fidx) = program
                    .functions
                    .iter()
                    .position(|f| f.name.eq_ignore_ascii_case(&fname))
                else {
                    let e = format!("Funzione '{}' non trovata.", fname);
                    self.fail(e.clone());
                    return StepResult::Error(e);
                };
                match self.push_user_function(program, fidx, &args, None) {
                    Ok(()) => StepResult::Continue,
                    Err(e) => {
                        self.fail(e.clone());
                        StepResult::Error(e)
                    }
                }
            }
            StmtKind::TurtleForward { distance, pen_down } => {
                match self.eval_expr(distance, program).and_then(|v| v.as_f64()) {
                    Ok(d) => {
                        if *pen_down && self.turtle.segments.len() >= 25_000 {
                            if let Some(last_snap) = self.history.back_mut() {
                                last_snap.turtle_evicted_front =
                                    self.turtle.segments.first().cloned();
                            }
                        }
                        self.turtle.forward(d, *pen_down);
                        StepResult::Continue
                    }
                    Err(e) => {
                        self.fail(e.clone());
                        StepResult::Error(e)
                    }
                }
            }
            StmtKind::TurtleTurn { angle, direction } => {
                match self.eval_expr(angle, program).and_then(|v| v.as_f64()) {
                    Ok(a) => {
                        self.turtle.turn(a, *direction);
                        StepResult::Continue
                    }
                    Err(e) => {
                        self.fail(e.clone());
                        StepResult::Error(e)
                    }
                }
            }
            StmtKind::TurtleHome => {
                self.turtle.home();
                StepResult::Continue
            }
            StmtKind::Open { expression, mode } => {
                let fname = match self.eval_expr(expression, program) {
                    Ok(v) => v.display_string().trim().to_string(),
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                if fname.is_empty() {
                    let e = "Nome file vuoto nell'istruzione Apri.".to_string();
                    self.fail(e.clone());
                    return StepResult::Error(e);
                }
                match mode {
                    FileMode::Write => {
                        self.virtual_files.insert(fname.clone(), String::new());
                        self.open_file = Some(OpenFileState {
                            name: fname.clone(),
                            mode: FileMode::Write,
                            read_lines: Vec::new(),
                            read_cursor: 0,
                        });
                        self.record_trace(format!("Apri {fname} (Scrittura)"), String::new());
                        StepResult::Continue
                    }
                    FileMode::Read => {
                        let Some(content) = self.virtual_files.get(&fname) else {
                            let e = format!("File '{fname}' non trovato nel filesystem virtuale.");
                            self.fail(e.clone());
                            return StepResult::Error(e);
                        };
                        let read_lines: Vec<String> =
                            content.lines().map(ToString::to_string).collect();
                        self.open_file = Some(OpenFileState {
                            name: fname.clone(),
                            mode: FileMode::Read,
                            read_lines,
                            read_cursor: 0,
                        });
                        self.record_trace(format!("Apri {fname} (Lettura)"), String::new());
                        StepResult::Continue
                    }
                }
            }
            StmtKind::Read { variable } => {
                let Some(ref mut open_state) = self.open_file else {
                    let e = "Nessun file aperto in modalità lettura.".to_string();
                    self.fail(e.clone());
                    return StepResult::Error(e);
                };
                if open_state.mode != FileMode::Read {
                    let e = format!(
                        "Il file '{}' è aperto in modalità scrittura, non lettura.",
                        open_state.name
                    );
                    self.fail(e.clone());
                    return StepResult::Error(e);
                }
                if open_state.read_cursor >= open_state.read_lines.len() {
                    let e = format!(
                        "Fine del file '{}' raggiunta (EOF): nessuna riga rimanente da leggere.",
                        open_state.name
                    );
                    self.fail(e.clone());
                    return StepResult::Error(e);
                }
                let raw_line = open_state.read_lines[open_state.read_cursor].clone();
                open_state.read_cursor += 1;

                let (var_name, idx_exprs) = match parse_target(variable) {
                    Ok(v) => v,
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                let idx = match self.eval_target_index(&idx_exprs, program) {
                    Ok(i) => i,
                    Err(e) => {
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                let var_type = self
                    .call_stack
                    .last()
                    .and_then(|f| f.get(&var_name))
                    .map(|e| e.var_type)
                    .unwrap_or(VarType::String);
                let parsed_val = match Value::parse_input(var_type, &raw_line) {
                    Ok(v) => v,
                    Err(e) => {
                        let msg = format!("Errore lettura da file per '{var_name}': {e}");
                        self.fail(msg.clone());
                        return StepResult::Error(msg);
                    }
                };
                let val_display = parsed_val.display_string();
                if let Err(e) = self.assign_target(&var_name, idx.clone(), parsed_val) {
                    self.fail(e.clone());
                    return StepResult::Error(e);
                }
                let target_lbl = match idx {
                    TargetIndex::Scalar => var_name,
                    TargetIndex::Array1D(i) => format!("{var_name}[{i}]"),
                    TargetIndex::Matrix2D(r, c) => format!("{var_name}[{r}][{c}]"),
                };
                self.record_trace(
                    format!("Leggi file {target_lbl} ← {val_display}"),
                    String::new(),
                );
                StepResult::Continue
            }
            StmtKind::Write { expression } => {
                let open_name = match &self.open_file {
                    Some(st) if st.mode == FileMode::Write => st.name.clone(),
                    Some(st) => {
                        let e = format!(
                            "Il file '{}' è aperto in modalità lettura, non scrittura.",
                            st.name
                        );
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                    None => {
                        let e = "Nessun file aperto in modalità scrittura.".to_string();
                        self.fail(e.clone());
                        return StepResult::Error(e);
                    }
                };
                match self.eval_expr(expression, program) {
                    Ok(val) => {
                        let text = val.display_string();
                        let entry = self.virtual_files.entry(open_name).or_default();
                        entry.push_str(&text);
                        entry.push('\n');
                        self.record_trace(format!("Scrivi file {}", expression.trim()), text);
                        StepResult::Continue
                    }
                    Err(e) => {
                        self.fail(e.clone());
                        StepResult::Error(e)
                    }
                }
            }
            StmtKind::Close => {
                self.open_file = None;
                self.record_trace("Chiudi file".into(), String::new());
                StepResult::Continue
            }
        }
    }

    fn push_user_function(
        &mut self,
        program: &Program,
        func_idx: usize,
        arg_exprs: &[String],
        assign_target: Option<(String, TargetIndex)>,
    ) -> Result<(), String> {
        let func: &Function = &program.functions[func_idx];
        if arg_exprs.len() != func.params.len() {
            return Err(format!(
                "La funzione '{}' richiede {} parametri, forniti {}.",
                func.name,
                func.params.len(),
                arg_exprs.len()
            ));
        }
        let mut evaluated_args = Vec::with_capacity(arg_exprs.len());
        for expr in arg_exprs {
            evaluated_args.push(self.eval_expr(expr, program)?);
        }
        let mut new_frame = StackFrame::new(func.name.clone(), func_idx);
        for (param, val) in func.params.iter().zip(evaluated_args) {
            let coerced = if param.is_array || param.is_matrix {
                val
            } else {
                val.coerce_to(param.var_type)?
            };
            new_frame.declare(&param.name, param.var_type, coerced);
        }
        if let Some(rt) = func.return_type {
            if !func.return_var.trim().is_empty() {
                new_frame.declare(&func.return_var, rt, Value::Unassigned(rt));
            }
        }
        self.call_stack.push(new_frame);
        self.exec_stack.push(ExecFrame::FunctionCall {
            func_idx,
            return_var: func.return_var.clone(),
            return_type: func.return_type,
            assign_target,
            body_pushed: false,
        });
        Ok(())
    }

    fn eval_target_index(
        &mut self,
        idx_exprs: &[String],
        program: &Program,
    ) -> Result<TargetIndex, String> {
        match idx_exprs.len() {
            0 => Ok(TargetIndex::Scalar),
            1 => {
                let n = self.eval_expr(&idx_exprs[0], program)?.as_i64()?;
                if n < 0 {
                    return Err("L'indice di un array non può essere negativo.".into());
                }
                Ok(TargetIndex::Array1D(n as usize))
            }
            2 => {
                let r = self.eval_expr(&idx_exprs[0], program)?.as_i64()?;
                let c = self.eval_expr(&idx_exprs[1], program)?.as_i64()?;
                if r < 0 || c < 0 {
                    return Err("Gli indici di una matrice non possono essere negativi.".into());
                }
                Ok(TargetIndex::Matrix2D(r as usize, c as usize))
            }
            _ => Err("Sono supportati al massimo 2 indici (vettore 1D o matrice 2D).".into()),
        }
    }

    fn assign_scalar(&mut self, name: &str, val: Value) -> Result<(), String> {
        self.assign_target(name, TargetIndex::Scalar, val)
    }

    fn assign_target(&mut self, name: &str, idx: TargetIndex, val: Value) -> Result<(), String> {
        let frame = self
            .call_stack
            .last_mut()
            .ok_or("Nessuno stack frame attivo.")?;
        match &idx {
            TargetIndex::Array1D(i) => {
                let i = *i;
                let entry = frame
                    .get_mut(name)
                    .ok_or_else(|| format!("Array '{}' non dichiarato.", name))?;
                if let Value::Array(vt, ref mut arr) = entry.value {
                    if i >= arr.len() {
                        return Err(format!(
                            "Indice array {} fuori intervallo (dimensione {}).",
                            i,
                            arr.len()
                        ));
                    }
                    arr[i] = val.coerce_to(vt)?;
                } else {
                    return Err(format!("'{}' non è un array.", name));
                }
            }
            TargetIndex::Matrix2D(r, c) => {
                let (r, c) = (*r, *c);
                let entry = frame
                    .get_mut(name)
                    .ok_or_else(|| format!("Matrice '{}' non dichiarata.", name))?;
                if let Value::Matrix(vt, ref mut grid) = entry.value {
                    let rows = grid.len();
                    let cols = grid.first().map_or(0, Vec::len);
                    if r >= rows || c >= cols {
                        return Err(format!(
                            "Indice matrice [{r}][{c}] fuori intervallo (dimensioni {rows}×{cols})."
                        ));
                    }
                    grid[r][c] = val.coerce_to(vt)?;
                } else {
                    return Err(format!("'{}' non è una matrice 2D.", name));
                }
            }
            TargetIndex::Scalar => {
                if let Some(entry) = frame.get_mut(name) {
                    let vt = entry.var_type;
                    entry.value = val.coerce_to(vt)?;
                } else {
                    // Comodità didattica: consente assegnazione anche se non ancora dichiarata esplicitamente
                    let vt = val.var_type();
                    frame.declare(name, vt, val);
                }
            }
        }
        self.last_written = Some((name.to_ascii_lowercase(), idx));
        Ok(())
    }

    fn fail(&mut self, msg: String) {
        self.error = Some(msg.clone());
        self.finished = true;
        self.console.push(ConsoleEntry {
            kind: ConsoleKind::Error,
            text: msg,
            finished_line: true,
        });
    }

    pub fn eval_expr(&mut self, source: &str, program: &Program) -> Result<Value, String> {
        let tokens = tokenize(source)?;
        let mut parser = ExprParser {
            tokens,
            pos: 0,
            interp: self,
            program,
        };
        let val = parser.parse_or()?;
        if parser.pos < parser.tokens.len() {
            return Err(format!(
                "Token inatteso nell'espressione: {:?}",
                parser.tokens[parser.pos]
            ));
        }
        Ok(val)
    }
}

/// Analizza una destinazione di assegnazione/input: `x`, `arr[i + 1]`, oppure `mat[r][c]`.
fn parse_target(raw: &str) -> Result<(String, Vec<String>), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Nome variabile mancante.".into());
    }
    let Some(first_open) = s.find('[') else {
        return Ok((s.to_string(), Vec::new()));
    };
    let name = s[..first_open].trim().to_string();
    if name.is_empty() {
        return Err("Nome array/matrice mancante.".into());
    }
    let mut indices = Vec::new();
    let mut rest = s[first_open..].trim();
    while !rest.is_empty() {
        if !rest.starts_with('[') {
            return Err("Sintassi indice non valida (atteso '[').".into());
        }
        let mut depth = 0i32;
        let mut close_pos = None;
        for (i, ch) in rest.char_indices() {
            match ch {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        close_pos = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = close_pos else {
            return Err("Parentesi quadra di chiusura mancante nell'indice.".into());
        };
        let idx = rest[1..end].trim().to_string();
        if idx.is_empty() {
            return Err("Indice mancante tra le parentesi quadre.".into());
        }
        indices.push(idx);
        rest = rest[end + 1..].trim();
    }
    if indices.len() > 2 {
        return Err("Sono supportati al massimo 2 indici (vettore 1D o matrice 2D).".into());
    }
    Ok((name, indices))
}

/// Riconosce una chiamata diretta del tipo `NomeFunzione(a, b)`.
fn parse_direct_call(raw: &str) -> Option<(String, Vec<String>)> {
    let s = raw.trim();
    let open = s.find('(')?;
    if !s.ends_with(')') {
        return None;
    }
    let name = s[..open].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let inner = s[open + 1..s.len() - 1].trim();
    if inner.is_empty() {
        return Some((name.to_string(), Vec::new()));
    }
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut start = 0usize;
    for (i, ch) in inner.char_indices() {
        match ch {
            '"' => in_str = !in_str,
            '(' | '[' if !in_str => depth += 1,
            ')' | ']' if !in_str => {
                depth -= 1;
                // Se la parentesi tonda iniziale si chiude prima della fine (es. `Fib(n-1) + Fib(n-2)`),
                // non è una singola chiamata diretta.
                if depth < 0 {
                    return None;
                }
            }
            ',' if !in_str && depth == 0 => {
                args.push(inner[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    if depth != 0 || in_str {
        return None;
    }
    args.push(inner[start..].trim().to_string());
    Some((name.to_string(), args))
}

// =============================================================================
// Tokenizer & Recursive Descent Expression Parser (Manuale pp. 36-39)
// =============================================================================

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Int(i64),
    Real(f64),
    Str(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Amp,
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    And,
    Or,
    Not,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            '[' => {
                out.push(Tok::LBracket);
                i += 1;
            }
            ']' => {
                out.push(Tok::RBracket);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            '+' => {
                out.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                out.push(Tok::Minus);
                i += 1;
            }
            '*' | '×' => {
                out.push(Tok::Star);
                i += 1;
            }
            '/' | '÷' => {
                out.push(Tok::Slash);
                i += 1;
            }
            '%' => {
                out.push(Tok::Percent);
                i += 1;
            }
            '^' => {
                out.push(Tok::Caret);
                i += 1;
            }
            '≤' => {
                out.push(Tok::Lte);
                i += 1;
            }
            '≥' => {
                out.push(Tok::Gte);
                i += 1;
            }
            '≠' => {
                out.push(Tok::Neq);
                i += 1;
            }
            '¬' => {
                out.push(Tok::Not);
                i += 1;
            }
            '∧' => {
                out.push(Tok::And);
                i += 1;
            }
            '∨' => {
                out.push(Tok::Or);
                i += 1;
            }
            'π' => {
                out.push(Tok::Ident("pi".into()));
                i += 1;
            }
            '&' => {
                if chars.get(i + 1) == Some(&'&') {
                    out.push(Tok::And);
                    i += 2;
                } else {
                    out.push(Tok::Amp);
                    i += 1;
                }
            }
            '|' => {
                if chars.get(i + 1) == Some(&'|') {
                    out.push(Tok::Or);
                    i += 2;
                } else {
                    return Err("Usa '||' oppure 'or' per l'OR logico.".into());
                }
            }
            '=' => {
                if chars.get(i + 1) == Some(&'=') {
                    i += 2;
                } else {
                    i += 1;
                }
                out.push(Tok::Eq);
            }
            '!' => {
                if chars.get(i + 1) == Some(&'=') {
                    out.push(Tok::Neq);
                    i += 2;
                } else {
                    out.push(Tok::Not);
                    i += 1;
                }
            }
            '<' => {
                if chars.get(i + 1) == Some(&'=') {
                    out.push(Tok::Lte);
                    i += 2;
                } else if chars.get(i + 1) == Some(&'>') {
                    out.push(Tok::Neq);
                    i += 2;
                } else {
                    out.push(Tok::Lt);
                    i += 1;
                }
            }
            '>' => {
                if chars.get(i + 1) == Some(&'=') {
                    out.push(Tok::Gte);
                    i += 2;
                } else {
                    out.push(Tok::Gt);
                    i += 1;
                }
            }
            '"' | '“' => {
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < chars.len() {
                    if chars[i] == '"' || chars[i] == '”' {
                        i += 1;
                        closed = true;
                        break;
                    }
                    s.push(chars[i]);
                    i += 1;
                }
                if !closed {
                    return Err("Manca la virgoletta di chiusura della stringa.".into());
                }
                out.push(Tok::Str(s));
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                let mut has_dot = c == '.';
                i += 1;
                while i < chars.len()
                    && (chars[i].is_ascii_digit() || (!has_dot && chars[i] == '.'))
                {
                    if chars[i] == '.' {
                        has_dot = true;
                    }
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                if has_dot {
                    let v = text
                        .parse::<f64>()
                        .map_err(|_| format!("Numero non valido: {text}"))?;
                    out.push(Tok::Real(v));
                } else {
                    let v = text
                        .parse::<i64>()
                        .map_err(|_| format!("Intero non valido: {text}"))?;
                    out.push(Tok::Int(v));
                }
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                match word.to_ascii_lowercase().as_str() {
                    "and" => out.push(Tok::And),
                    "or" => out.push(Tok::Or),
                    "not" => out.push(Tok::Not),
                    "mod" => out.push(Tok::Percent),
                    _ => out.push(Tok::Ident(word)),
                }
            }
            other => {
                return Err(format!(
                    "Carattere non riconosciuto nell'espressione: '{other}'."
                ))
            }
        }
    }
    if out.is_empty() {
        return Err("Espressione vuota.".into());
    }
    Ok(out)
}

struct ExprParser<'a> {
    tokens: Vec<Tok>,
    pos: usize,
    interp: &'a mut Interpreter,
    program: &'a Program,
}

impl<'a> ExprParser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    // Precedenza 1: OR (||, or, ∨)
    fn parse_or(&mut self) -> Result<Value, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Tok::Or)) {
            self.pos += 1;
            let right = self.parse_and()?;
            left = Value::Boolean(left.as_bool()? || right.as_bool()?);
        }
        Ok(left)
    }

    // Precedenza 2: AND (&&, and, ∧)
    fn parse_and(&mut self) -> Result<Value, String> {
        let mut left = self.parse_relational()?;
        while matches!(self.peek(), Some(Tok::And)) {
            self.pos += 1;
            let right = self.parse_relational()?;
            left = Value::Boolean(left.as_bool()? && right.as_bool()?);
        }
        Ok(left)
    }

    // Precedenza 3: Relazionali (==, =, !=, <>, <, <=, >, >=)
    fn parse_relational(&mut self) -> Result<Value, String> {
        let left = self.parse_concat()?;
        let op = match self.peek() {
            Some(Tok::Eq) => Some(Tok::Eq),
            Some(Tok::Neq) => Some(Tok::Neq),
            Some(Tok::Lt) => Some(Tok::Lt),
            Some(Tok::Lte) => Some(Tok::Lte),
            Some(Tok::Gt) => Some(Tok::Gt),
            Some(Tok::Gte) => Some(Tok::Gte),
            _ => None,
        };
        if let Some(op) = op {
            self.pos += 1;
            let right = self.parse_concat()?;
            return compare_values(&left, &op, &right);
        }
        Ok(left)
    }

    // Precedenza 4: Concatenazione (&)
    fn parse_concat(&mut self) -> Result<Value, String> {
        let mut left = self.parse_add()?;
        while matches!(self.peek(), Some(Tok::Amp)) {
            self.pos += 1;
            let right = self.parse_add()?;
            left = Value::String(format!(
                "{}{}",
                left.display_string(),
                right.display_string()
            ));
        }
        Ok(left)
    }

    // Precedenza 5: Addizione e sottrazione (+, -)
    fn parse_add(&mut self) -> Result<Value, String> {
        let mut left = self.parse_mul()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.pos += 1;
                    let right = self.parse_mul()?;
                    left = match (&left, &right) {
                        (Value::Integer(a), Value::Integer(b)) => Value::Integer(a + b),
                        (Value::String(a), _) => {
                            Value::String(format!("{a}{}", right.display_string()))
                        }
                        (_, Value::String(b)) => {
                            Value::String(format!("{}{b}", left.display_string()))
                        }
                        _ => Value::Real(left.as_f64()? + right.as_f64()?),
                    };
                }
                Some(Tok::Minus) => {
                    self.pos += 1;
                    let right = self.parse_mul()?;
                    left = match (&left, &right) {
                        (Value::Integer(a), Value::Integer(b)) => Value::Integer(a - b),
                        _ => Value::Real(left.as_f64()? - right.as_f64()?),
                    };
                }
                _ => break,
            }
        }
        Ok(left)
    }

    // Precedenza 6: Moltiplicazione, divisione, modulo (*, /, %, mod)
    fn parse_mul(&mut self) -> Result<Value, String> {
        let mut left = self.parse_power()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.pos += 1;
                    let right = self.parse_power()?;
                    left = match (&left, &right) {
                        (Value::Integer(a), Value::Integer(b)) => Value::Integer(a * b),
                        _ => Value::Real(left.as_f64()? * right.as_f64()?),
                    };
                }
                Some(Tok::Slash) => {
                    self.pos += 1;
                    let right = self.parse_power()?;
                    let d = right.as_f64()?;
                    if d == 0.0 {
                        return Err("Divisione per zero.".into());
                    }
                    // Come da manuale p. 37: "La divisione ritorna sempre un numero reale"
                    left = Value::Real(left.as_f64()? / d);
                }
                Some(Tok::Percent) => {
                    self.pos += 1;
                    let right = self.parse_power()?;
                    let b = right.as_i64()?;
                    if b == 0 {
                        return Err("Modulo per zero.".into());
                    }
                    left = Value::Integer(left.as_i64()? % b);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    // Precedenza 7: Potenza (^)
    fn parse_power(&mut self) -> Result<Value, String> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.pos += 1;
            let exp = self.parse_power()?;
            return Ok(Value::Real(base.as_f64()?.powf(exp.as_f64()?)));
        }
        Ok(base)
    }

    // Precedenza 8: Unari (-, +, !, not)
    fn parse_unary(&mut self) -> Result<Value, String> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.pos += 1;
                let v = self.parse_unary()?;
                match v {
                    Value::Integer(n) => Ok(Value::Integer(-n)),
                    _ => Ok(Value::Real(-v.as_f64()?)),
                }
            }
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Tok::Not) => {
                self.pos += 1;
                let v = self.parse_unary()?;
                Ok(Value::Boolean(!v.as_bool()?))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Value, String> {
        let tok = self
            .peek()
            .cloned()
            .ok_or_else(|| "Espressione incompleta.".to_string())?;
        match tok {
            Tok::Int(n) => {
                self.pos += 1;
                Ok(Value::Integer(n))
            }
            Tok::Real(r) => {
                self.pos += 1;
                Ok(Value::Real(r))
            }
            Tok::Str(s) => {
                self.pos += 1;
                Ok(Value::String(s))
            }
            Tok::LParen => {
                self.pos += 1;
                let v = self.parse_or()?;
                if !matches!(self.peek(), Some(Tok::RParen)) {
                    return Err("Manca una parentesi di chiusura ')'.".into());
                }
                self.pos += 1;
                Ok(v)
            }
            Tok::Ident(name) => {
                self.pos += 1;
                // Chiamata di funzione predefinita?
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Tok::RParen)) {
                        loop {
                            args.push(self.parse_or()?);
                            if matches!(self.peek(), Some(Tok::Comma)) {
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.peek(), Some(Tok::RParen)) {
                        return Err(format!("Manca ')' nella chiamata a {name}."));
                    }
                    self.pos += 1;
                    return self.call_builtin(&name, &args);
                }

                // Costanti predefinite (Manuale p. 39)
                match name.to_ascii_lowercase().as_str() {
                    "true" | "vero" => return Ok(Value::Boolean(true)),
                    "false" | "falso" => return Ok(Value::Boolean(false)),
                    "pi" => return Ok(Value::Real(PI)),
                    _ => {}
                }

                // Accesso array/matrice: arr[idx] oppure mat[r][c]
                if matches!(self.peek(), Some(Tok::LBracket)) {
                    self.pos += 1;
                    let idx1 = self.parse_or()?.as_i64()?;
                    if !matches!(self.peek(), Some(Tok::RBracket)) {
                        return Err(format!("Manca ']' nell'accesso a {name}."));
                    }
                    self.pos += 1;
                    if idx1 < 0 {
                        return Err("Indice negativo.".into());
                    }
                    // Controlla se segue un secondo indice `[c]` per Matrice 2D
                    if matches!(self.peek(), Some(Tok::LBracket)) {
                        self.pos += 1;
                        let idx2 = self.parse_or()?.as_i64()?;
                        if !matches!(self.peek(), Some(Tok::RBracket)) {
                            return Err(format!(
                                "Manca ']' nel secondo indice della matrice {name}."
                            ));
                        }
                        self.pos += 1;
                        if idx2 < 0 {
                            return Err("Indice di colonna negativo.".into());
                        }
                        let entry = self
                            .interp
                            .call_stack
                            .last()
                            .and_then(|f| f.get(&name))
                            .ok_or_else(|| format!("Matrice '{name}' non dichiarata."))?;
                        if let Value::Matrix(_, grid) = &entry.value {
                            let r = idx1 as usize;
                            let c = idx2 as usize;
                            let rows = grid.len();
                            let cols = grid.first().map_or(0, Vec::len);
                            return grid.get(r).and_then(|row| row.get(c)).cloned().ok_or_else(|| {
                                format!(
                                    "Indice [{r}][{c}] fuori intervallo per '{name}' (dimensioni {rows}×{cols})."
                                )
                            });
                        }
                        return Err(format!("'{name}' non è una matrice 2D."));
                    }
                    let entry = self
                        .interp
                        .call_stack
                        .last()
                        .and_then(|f| f.get(&name))
                        .ok_or_else(|| format!("Array '{name}' non dichiarato."))?;
                    if let Value::Array(_, items) = &entry.value {
                        let i = idx1 as usize;
                        return items.get(i).cloned().ok_or_else(|| {
                            format!(
                                "Indice {i} fuori intervallo per '{name}' (dimensione {}).",
                                items.len()
                            )
                        });
                    }
                    return Err(format!("'{name}' non è un array."));
                }

                // Lookup variabile nello stack frame corrente
                let entry = self
                    .interp
                    .call_stack
                    .last()
                    .and_then(|f| f.get(&name))
                    .ok_or_else(|| format!("La variabile '{name}' non è stata dichiarata."))?;
                if matches!(entry.value, Value::Unassigned(_)) {
                    return Err(format!("La variabile '{name}' non ha ancora un valore."));
                }
                Ok(entry.value.clone())
            }
            other => Err(format!("Elemento inatteso nell'espressione: {other:?}")),
        }
    }

    fn call_builtin(&mut self, name: &str, args: &[Value]) -> Result<Value, String> {
        let lower = name.to_ascii_lowercase();
        let need = |n: usize| -> Result<(), String> {
            if args.len() != n {
                Err(format!("{name} richiede {n} argomento/i."))
            } else {
                Ok(())
            }
        };
        match lower.as_str() {
            "abs" => {
                need(1)?;
                match &args[0] {
                    Value::Integer(n) => Ok(Value::Integer(n.abs())),
                    v => Ok(Value::Real(v.as_f64()?.abs())),
                }
            }
            "sqrt" => {
                need(1)?;
                let x = args[0].as_f64()?;
                if x < 0.0 {
                    return Err("Sqrt di un numero negativo.".into());
                }
                Ok(Value::Real(x.sqrt()))
            }
            "sin" => {
                need(1)?;
                Ok(Value::Real(args[0].as_f64()?.sin()))
            }
            "cos" => {
                need(1)?;
                Ok(Value::Real(args[0].as_f64()?.cos()))
            }
            "tan" => {
                need(1)?;
                Ok(Value::Real(args[0].as_f64()?.tan()))
            }
            "arcsin" => {
                need(1)?;
                Ok(Value::Real(args[0].as_f64()?.asin()))
            }
            "arccos" => {
                need(1)?;
                Ok(Value::Real(args[0].as_f64()?.acos()))
            }
            "arctan" => {
                need(1)?;
                Ok(Value::Real(args[0].as_f64()?.atan()))
            }
            "int" => {
                need(1)?;
                Ok(Value::Integer(args[0].as_f64()?.trunc() as i64))
            }
            "ln" | "log" => {
                need(1)?;
                let x = args[0].as_f64()?;
                if x <= 0.0 {
                    return Err("Logaritmo definito solo per numeri positivi.".into());
                }
                Ok(Value::Real(x.ln()))
            }
            "log10" => {
                need(1)?;
                let x = args[0].as_f64()?;
                if x <= 0.0 {
                    return Err("Log10 definito solo per numeri positivi.".into());
                }
                Ok(Value::Real(x.log10()))
            }
            "sgn" => {
                need(1)?;
                let x = args[0].as_f64()?;
                Ok(Value::Integer(if x > 0.0 {
                    1
                } else if x < 0.0 {
                    -1
                } else {
                    0
                }))
            }
            "len" => {
                need(1)?;
                Ok(Value::Integer(
                    args[0].display_string().chars().count() as i64
                ))
            }
            "char" => {
                need(2)?;
                let s = args[0].display_string();
                let i = args[1].as_i64()?;
                if i < 0 {
                    return Err("Indice carattere negativo in Char(s, i).".into());
                }
                let ch = s
                    .chars()
                    .nth(i as usize)
                    .ok_or_else(|| format!("Indice {i} fuori dalla lunghezza di \"{s}\"."))?;
                Ok(Value::String(ch.to_string()))
            }
            "tochar" => {
                need(1)?;
                let code = args[0].as_i64()? as u32;
                let ch = char::from_u32(code).ok_or("Codice carattere non valido.")?;
                Ok(Value::String(ch.to_string()))
            }
            "tocode" => {
                need(1)?;
                let s = args[0].display_string();
                let ch = s.chars().next().ok_or("Stringa vuota in ToCode.")?;
                Ok(Value::Integer(ch as i64))
            }
            "tofixed" => {
                need(2)?;
                let r = args[0].as_f64()?;
                let digits = args[1].as_i64()?.clamp(0, 12) as usize;
                Ok(Value::String(format!("{r:.digits$}")))
            }
            "tointeger" => {
                need(1)?;
                let s = args[0].display_string();
                let n = s
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| format!("Impossibile convertire '{s}' in Intero."))?;
                Ok(Value::Integer(n.trunc() as i64))
            }
            "toreal" => {
                need(1)?;
                let s = args[0].display_string();
                let r = s
                    .trim()
                    .replace(',', ".")
                    .parse::<f64>()
                    .map_err(|_| format!("Impossibile convertire '{s}' in Reale."))?;
                Ok(Value::Real(r))
            }
            "tostring" => {
                need(1)?;
                Ok(Value::String(args[0].display_string()))
            }
            "random" => {
                need(1)?;
                let n = args[0].as_i64()?;
                Ok(Value::Integer(self.interp.next_random(n)?))
            }
            "size" => {
                need(1)?;
                match &args[0] {
                    Value::Array(_, items) => Ok(Value::Integer(items.len() as i64)),
                    Value::Matrix(_, grid) => {
                        let rows = grid.len();
                        let cols = grid.first().map_or(0, Vec::len);
                        Ok(Value::Integer((rows * cols) as i64))
                    }
                    _ => Err("Size(a) richiede un array o una matrice.".into()),
                }
            }
            "rows" | "righe" => {
                need(1)?;
                match &args[0] {
                    Value::Matrix(_, grid) => Ok(Value::Integer(grid.len() as i64)),
                    Value::Array(_, items) => Ok(Value::Integer(items.len() as i64)),
                    _ => Err("Rows(m) richiede una matrice 2D.".into()),
                }
            }
            "cols" | "colonne" => {
                need(1)?;
                match &args[0] {
                    Value::Matrix(_, grid) => {
                        let cols = grid.first().map_or(0, Vec::len);
                        Ok(Value::Integer(cols as i64))
                    }
                    _ => Err("Cols(m) richiede una matrice 2D.".into()),
                }
            }
            "eof" => {
                need(0)?;
                let at_eof = match &self.interp.open_file {
                    Some(st) if st.mode == FileMode::Read => st.read_cursor >= st.read_lines.len(),
                    _ => true,
                };
                Ok(Value::Boolean(at_eof))
            }
            _ => {
                // Valutazione sincrona di una funzione utente dentro un'espressione!
                if let Some(fidx) = self
                    .program
                    .functions
                    .iter()
                    .position(|f| f.name.eq_ignore_ascii_case(name))
                {
                    let func = &self.program.functions[fidx];
                    if args.len() != func.params.len() {
                        return Err(format!(
                            "La funzione '{}' richiede {} parametri.",
                            func.name,
                            func.params.len()
                        ));
                    }
                    let next_sync_depth = self.interp.sync_call_depth + 1;
                    if next_sync_depth > 32 || self.interp.call_stack.len() + next_sync_depth > 256
                    {
                        return Err(
                            "Errore di Stack Overflow: troppe chiamate ricorsive annidate.".into(),
                        );
                    }
                    let mut sub = Box::new(Interpreter::start_without_history(self.program));
                    sub.rng_state = self.interp.rng_state;
                    sub.steps = self.interp.steps;
                    sub.sync_call_depth = next_sync_depth;
                    sub.virtual_files = std::mem::take(&mut self.interp.virtual_files);
                    sub.open_file = self.interp.open_file.take();
                    let mut frame = StackFrame::new(func.name.clone(), fidx);
                    for (p, v) in func.params.iter().zip(args.iter().cloned()) {
                        let coerced = if p.is_array || p.is_matrix {
                            v
                        } else {
                            v.coerce_to(p.var_type)?
                        };
                        frame.declare(&p.name, p.var_type, coerced);
                    }
                    if let Some(rt) = func.return_type {
                        if !func.return_var.trim().is_empty() {
                            frame.declare(&func.return_var, rt, Value::Unassigned(rt));
                        }
                    }
                    sub.call_stack = vec![frame];
                    sub.exec_stack = vec![ExecFrame::Block {
                        stmts: Arc::from(func.body.as_slice()),
                        next_idx: 0,
                    }];
                    let mut sub_err: Option<String> = None;
                    loop {
                        match sub.step(self.program) {
                            StepResult::Continue => {}
                            StepResult::Finished => break,
                            StepResult::Error(e) => {
                                sub_err = Some(e);
                                break;
                            }
                            StepResult::WaitingInput => {
                                sub_err = Some(
                                    "Input non supportato dentro una chiamata in espressione."
                                        .into(),
                                );
                                break;
                            }
                            StepResult::BreakpointHit(_) => {}
                        }
                    }
                    self.interp.rng_state = sub.rng_state;
                    self.interp.steps = sub.steps;
                    self.interp.console.extend(sub.console);
                    self.interp.virtual_files = sub.virtual_files;
                    self.interp.open_file = sub.open_file;
                    if let Some(e) = sub_err {
                        return Err(e);
                    }
                    if let Some(rt) = func.return_type {
                        let rv = sub
                            .call_stack
                            .last()
                            .and_then(|f| f.get(&func.return_var))
                            .map(|e| e.value.clone())
                            .unwrap_or(Value::Unassigned(rt));
                        return Ok(rv);
                    }
                    return Err(format!(
                        "La procedura '{}' non restituisce un valore.",
                        func.name
                    ));
                }
                Err(format!("Funzione sconosciuta: '{name}'."))
            }
        }
    }
}

fn compare_values(left: &Value, op: &Tok, right: &Value) -> Result<Value, String> {
    let res = match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => match op {
            Tok::Eq => a == b,
            Tok::Neq => a != b,
            Tok::Lt => a < b,
            Tok::Lte => a <= b,
            Tok::Gt => a > b,
            Tok::Gte => a >= b,
            _ => unreachable!(),
        },
        (Value::Integer(_) | Value::Real(_), Value::Integer(_) | Value::Real(_)) => {
            let a = left.as_f64()?;
            let b = right.as_f64()?;
            match op {
                Tok::Eq => (a - b).abs() < 1e-12,
                Tok::Neq => (a - b).abs() >= 1e-12,
                Tok::Lt => a < b,
                Tok::Lte => a <= b,
                Tok::Gt => a > b,
                Tok::Gte => a >= b,
                _ => unreachable!(),
            }
        }
        (Value::String(a), Value::String(b)) => match op {
            Tok::Eq => a == b,
            Tok::Neq => a != b,
            Tok::Lt => a < b,
            Tok::Lte => a <= b,
            Tok::Gt => a > b,
            Tok::Gte => a >= b,
            _ => unreachable!(),
        },
        (Value::Boolean(a), Value::Boolean(b)) => match op {
            Tok::Eq => a == b,
            Tok::Neq => a != b,
            _ => return Err("I booleani supportano solo == e !=.".into()),
        },
        _ => return Err("Impossibile confrontare valori di tipo diverso.".into()),
    };
    Ok(Value::Boolean(res))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_flowgorithm_operators_and_builtins() {
        let prog = Program::new();
        let mut interp = Interpreter::start(&prog);
        assert_eq!(
            interp.eval_expr("1 + 3 ^ 2", &prog).unwrap(),
            Value::Real(10.0)
        );
        assert_eq!(
            interp.eval_expr("10 mod 3", &prog).unwrap(),
            Value::Integer(1)
        );
        assert_eq!(
            interp.eval_expr("10 % 3", &prog).unwrap(),
            Value::Integer(1)
        );
        assert_eq!(
            interp.eval_expr("\"Ciao \" & 42", &prog).unwrap(),
            Value::String("Ciao 42".into())
        );
        assert_eq!(
            interp.eval_expr("Len(\"casa\")", &prog).unwrap(),
            Value::Integer(4)
        );
        assert_eq!(
            interp.eval_expr("Char(\"casa\", 1)", &prog).unwrap(),
            Value::String("a".into())
        );
        assert_eq!(
            interp.eval_expr("ToFixed(123.456, 1)", &prog).unwrap(),
            Value::String("123.5".into())
        );
        assert_eq!(
            interp.eval_expr("5 > 3 and not (2 == 4)", &prog).unwrap(),
            Value::Boolean(true)
        );
    }

    #[test]
    fn runs_example_sum_loop_end_to_end() {
        let prog = Program::example_sum_loop();
        let mut interp = Interpreter::start(&prog);
        loop {
            match interp.step(&prog) {
                StepResult::Continue => {}
                StepResult::WaitingInput => {
                    interp.submit_input("5").unwrap();
                }
                StepResult::Finished => break,
                other => panic!("esito inatteso: {other:?}"),
            }
        }
        assert!(interp.console.iter().any(|c| c.text.contains("15")));
    }

    #[test]
    fn runs_turtle_star_and_produces_segments() {
        let prog = Program::example_turtle_star();
        let mut interp = Interpreter::start(&prog);
        while !matches!(interp.step(&prog), StepResult::Finished) {}
        assert_eq!(interp.turtle.segments.len(), 36);
        assert!(interp.turtle.used);
    }

    #[test]
    fn supports_arrays_user_functions_and_conditional_breakpoints() {
        use crate::model::Parameter;
        let mut prog = Program::new();
        let mut f_double = Function {
            name: "Doppio".into(),
            params: vec![Parameter {
                name: "x".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: Vec::new(),
        };
        let s1 = prog.alloc_id();
        f_double.body.push(Statement::new(
            s1,
            StmtKind::Assign {
                variable: "ris".into(),
                expression: "x * 2".into(),
            },
        ));
        prog.functions.push(f_double);

        let a_decl = prog.alloc_id();
        let a_set = prog.alloc_id();
        let r_decl = prog.alloc_id();
        let r_call = prog.alloc_id();
        let bp = prog.alloc_id();
        let out = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                a_decl,
                StmtKind::Declare {
                    names: vec!["v".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "3".into(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a_set,
                StmtKind::Assign {
                    variable: "v[1]".into(),
                    expression: "7".into(),
                },
            ),
            Statement::new(
                r_decl,
                StmtKind::Declare {
                    names: vec!["res".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                r_call,
                StmtKind::Assign {
                    variable: "res".into(),
                    expression: "Doppio(v[1])".into(),
                },
            ),
            Statement::new(
                bp,
                StmtKind::Breakpoint {
                    condition: "res == 14".into(),
                },
            ),
            Statement::new(
                out,
                StmtKind::Output {
                    expression: "res & \"-\" & Size(v)".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        let mut hit_bp = false;
        loop {
            match interp.step(&prog) {
                StepResult::Continue => {}
                StepResult::BreakpointHit(id) => {
                    assert_eq!(id, bp);
                    hit_bp = true;
                }
                StepResult::Finished => break,
                other => panic!("esito inatteso: {other:?}"),
            }
        }
        assert!(hit_bp);
        assert_eq!(interp.console.last().unwrap().text, "14-3");
    }

    fn run_with_inputs(prog: &Program, inputs: &[&str]) -> Vec<String> {
        let mut interp = Interpreter::start(prog);
        let mut idx = 0usize;
        loop {
            match interp.step(prog) {
                StepResult::Continue | StepResult::BreakpointHit(_) => {}
                StepResult::WaitingInput => {
                    let val = inputs
                        .get(idx)
                        .unwrap_or_else(|| panic!("Input #{idx} mancante nel test"));
                    idx += 1;
                    interp.submit_input(val).unwrap();
                }
                StepResult::Finished => break,
                StepResult::Error(e) => panic!("Errore esecuzione imprevisto: {e}"),
            }
        }
        interp.console.into_iter().map(|c| c.text).collect()
    }

    #[test]
    fn executes_all_new_school_examples_correctly() {
        let out_even = run_with_inputs(&Program::example_even_odd(), &["42"]);
        assert_eq!(out_even.last().unwrap(), "42 è PARI");

        let out_odd = run_with_inputs(&Program::example_even_odd(), &["7"]);
        assert_eq!(out_odd.last().unwrap(), "7 è DISPARI");

        let out_max = run_with_inputs(&Program::example_max_of_n(), &["4", "3", "12.5", "-2", "9"]);
        assert_eq!(out_max.last().unwrap(), "Il valore massimo è: 12.5");

        let out_avg = run_with_inputs(&Program::example_array_average(), &["3", "6", "8", "10"]);
        assert_eq!(out_avg.last().unwrap(), "La media dei voti è: 8.0");

        let out_mat = run_with_inputs(&Program::example_matrix_2d(), &[]);
        assert_eq!(
            out_mat.last().unwrap(),
            "Somma diagonale principale (3x3): 14"
        );
    }

    #[test]
    fn records_trace_table_and_last_written_matrix_cell() {
        let prog = Program::example_matrix_2d();
        let mut interp = Interpreter::start(&prog);
        let mut saw_matrix_write = false;
        while !matches!(interp.step(&prog), StepResult::Finished) {
            if matches!(
                interp.last_written,
                Some((ref name, TargetIndex::Matrix2D(2, 2))) if name == "mat"
            ) {
                saw_matrix_write = true;
            }
        }
        assert!(saw_matrix_write);
        assert!(!interp.trace_log.is_empty());
        let csv = interp.trace_to_csv();
        assert!(csv.starts_with("Passo,Istruzione,"));
        assert!(csv.contains("mat[2][2] = 9"));
        assert!(csv.contains("Somma diagonale principale (3x3): 14"));
    }

    #[test]
    fn recursive_factorial_tracks_call_stack_snapshot_mid_recursion() {
        use crate::model::Parameter;

        let mut prog = Program::new();
        let mut f_fact = Function {
            name: "Fattoriale".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: Vec::new(),
        };

        let s_if = prog.alloc_id();
        let s_base = prog.alloc_id();
        let s_decl_tmp = prog.alloc_id();
        let s_rec = prog.alloc_id();
        let s_mul = prog.alloc_id();
        f_fact.body.push(Statement::new(
            s_if,
            StmtKind::If {
                condition: "n <= 1".into(),
                true_branch: vec![Statement::new(
                    s_base,
                    StmtKind::Assign {
                        variable: "ris".into(),
                        expression: "1".into(),
                    },
                )],
                false_branch: vec![
                    Statement::new(
                        s_decl_tmp,
                        StmtKind::Declare {
                            names: vec!["sub".into()],
                            var_type: VarType::Integer,
                            is_array: false,
                            array_size: String::new(),
                            array_cols: String::new(),
                        },
                    ),
                    Statement::new(
                        s_rec,
                        StmtKind::Assign {
                            variable: "sub".into(),
                            expression: "Fattoriale(n - 1)".into(),
                        },
                    ),
                    Statement::new(
                        s_mul,
                        StmtKind::Assign {
                            variable: "ris".into(),
                            expression: "n * sub".into(),
                        },
                    ),
                ],
            },
        ));
        prog.functions.push(f_fact);

        let d_ans = prog.alloc_id();
        let a_call = prog.alloc_id();
        let o_res = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_ans,
                StmtKind::Declare {
                    names: vec!["ans".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a_call,
                StmtKind::Assign {
                    variable: "ans".into(),
                    expression: "Fattoriale(5)".into(),
                },
            ),
            Statement::new(
                o_res,
                StmtKind::Output {
                    expression: "ans".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        let initial_snap = interp.call_stack_snapshot();
        assert_eq!(initial_snap.len(), 1);
        assert_eq!(initial_snap[0].function_name, "Main");
        assert_eq!(initial_snap[0].depth, 0);
        assert!(initial_snap[0].locals.is_empty());

        let mut peak_snapshot: Vec<StackFrameSnapshot> = Vec::new();
        loop {
            match interp.step(&prog) {
                StepResult::Continue => {
                    let snap = interp.call_stack_snapshot();
                    if snap.len() > peak_snapshot.len() {
                        peak_snapshot = snap;
                    }
                }
                StepResult::Finished => break,
                other => panic!("Esito inatteso in Fattoriale(5): {other:?}"),
            }
        }

        // 1 frame Main + 5 frame Fattoriale(5..=1) = 6 frame totali
        assert_eq!(peak_snapshot.len(), 6);
        assert_eq!(peak_snapshot[0].function_name, "Main");
        assert_eq!(peak_snapshot[0].depth, 0);
        assert_eq!(
            peak_snapshot[0].locals,
            vec![("ans".into(), "Intero".into(), "(non assegnata)".into())]
        );

        for (depth, expected_n) in (1..=5).zip((1..=5).rev()) {
            let frame = &peak_snapshot[depth];
            assert_eq!(frame.function_name, "Fattoriale");
            assert_eq!(frame.depth, depth);
            assert!(
                frame.locals.iter().any(|(name, ty, val)| name == "n"
                    && ty == "Intero"
                    && val == &expected_n.to_string()),
                "Frame depth={depth} atteso n={expected_n}, trovato {:?}",
                frame.locals
            );
        }

        assert_eq!(interp.console.last().unwrap().text, "120");
        let final_snap = interp.call_stack_snapshot();
        assert_eq!(final_snap.len(), 1);
        assert_eq!(final_snap[0].function_name, "Main");
        assert_eq!(
            final_snap[0].locals,
            vec![("ans".into(), "Intero".into(), "120".into())]
        );
    }

    #[test]
    fn recursive_fibonacci_step_and_expression_forms() {
        use crate::model::Parameter;

        // 1) Forma Flowgorithm a chiamate dirette (stack visibile passo-passo)
        let mut prog = Program::new();
        let mut f_fib = Function {
            name: "Fib".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: Vec::new(),
        };
        let s_if = prog.alloc_id();
        let s_base = prog.alloc_id();
        let s_decl = prog.alloc_id();
        let s_a = prog.alloc_id();
        let s_b = prog.alloc_id();
        let s_sum = prog.alloc_id();
        f_fib.body.push(Statement::new(
            s_if,
            StmtKind::If {
                condition: "n <= 1".into(),
                true_branch: vec![Statement::new(
                    s_base,
                    StmtKind::Assign {
                        variable: "ris".into(),
                        expression: "n".into(),
                    },
                )],
                false_branch: vec![
                    Statement::new(
                        s_decl,
                        StmtKind::Declare {
                            names: vec!["a".into(), "b".into()],
                            var_type: VarType::Integer,
                            is_array: false,
                            array_size: String::new(),
                            array_cols: String::new(),
                        },
                    ),
                    Statement::new(
                        s_a,
                        StmtKind::Assign {
                            variable: "a".into(),
                            expression: "Fib(n - 1)".into(),
                        },
                    ),
                    Statement::new(
                        s_b,
                        StmtKind::Assign {
                            variable: "b".into(),
                            expression: "Fib(n - 2)".into(),
                        },
                    ),
                    Statement::new(
                        s_sum,
                        StmtKind::Assign {
                            variable: "ris".into(),
                            expression: "a + b".into(),
                        },
                    ),
                ],
            },
        ));
        prog.functions.push(f_fib);

        let d_out = prog.alloc_id();
        let c_out = prog.alloc_id();
        let p_out = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_out,
                StmtKind::Declare {
                    names: vec!["f".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                c_out,
                StmtKind::Assign {
                    variable: "f".into(),
                    expression: "Fib(6)".into(),
                },
            ),
            Statement::new(
                p_out,
                StmtKind::Output {
                    expression: "f".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        let mut max_depth = 0usize;
        let mut saw_nested_fib_locals = false;
        loop {
            match interp.step(&prog) {
                StepResult::Continue => {
                    let snap = interp.call_stack_snapshot();
                    if let Some(top) = snap.last() {
                        max_depth = max_depth.max(top.depth);
                    }
                    // Verifica che lungo il ramo sinistro Fib(6)->Fib(5)->...->Fib(1) siano tutti presenti
                    if snap.len() == 7 {
                        let ns: Vec<String> = snap[1..]
                            .iter()
                            .filter_map(|fr| {
                                fr.locals
                                    .iter()
                                    .find(|(k, _, _)| k == "n")
                                    .map(|(_, _, v)| v.clone())
                            })
                            .collect();
                        if ns == vec!["6", "5", "4", "3", "2", "1"] {
                            saw_nested_fib_locals = true;
                        }
                    }
                }
                StepResult::Finished => break,
                other => panic!("Esito inatteso in Fib(6): {other:?}"),
            }
        }
        assert_eq!(max_depth, 6);
        assert!(saw_nested_fib_locals);
        assert_eq!(interp.console.last().unwrap().text, "8");

        // 2) Forma compatta in espressione `ris = Fib(n - 1) + Fib(n - 2)` (verifica fix parse_direct_call)
        let mut prog2 = Program::new();
        let mut f_fib2 = Function {
            name: "Fib".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: Vec::new(),
        };
        let i1 = prog2.alloc_id();
        let i2 = prog2.alloc_id();
        let i3 = prog2.alloc_id();
        f_fib2.body.push(Statement::new(
            i1,
            StmtKind::If {
                condition: "n <= 1".into(),
                true_branch: vec![Statement::new(
                    i2,
                    StmtKind::Assign {
                        variable: "ris".into(),
                        expression: "n".into(),
                    },
                )],
                false_branch: vec![Statement::new(
                    i3,
                    StmtKind::Assign {
                        variable: "ris".into(),
                        expression: "Fib(n - 1) + Fib(n - 2)".into(),
                    },
                )],
            },
        ));
        prog2.functions.push(f_fib2);
        let o2 = prog2.alloc_id();
        prog2.functions[0].body = vec![Statement::new(
            o2,
            StmtKind::Output {
                expression: "Fib(7)".into(),
                newline: true,
            },
        )];
        let out = run_with_inputs(&prog2, &[]);
        assert_eq!(out.last().unwrap(), "13");
    }

    #[test]
    fn matrix_2d_passed_to_function_with_rows_cols_and_snapshot() {
        use crate::model::Parameter;

        let mut prog = Program::new();

        // Funzione utente: SommaMatrice(m[][]) -> somma elementi usando Rows(m) e Cols(m)
        let mut f_sum = Function {
            name: "SommaMatrice".into(),
            params: vec![Parameter {
                name: "m".into(),
                var_type: VarType::Integer,
                is_array: true,
                is_matrix: true,
            }],
            return_type: Some(VarType::Integer),
            return_var: "tot".into(),
            body: Vec::new(),
        };
        let s_decl = prog.alloc_id();
        let s_init = prog.alloc_id();
        let s_for_r = prog.alloc_id();
        let s_for_c = prog.alloc_id();
        let s_acc = prog.alloc_id();
        f_sum.body = vec![
            Statement::new(
                s_decl,
                StmtKind::Declare {
                    names: vec!["r".into(), "c".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                s_init,
                StmtKind::Assign {
                    variable: "tot".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                s_for_r,
                StmtKind::For {
                    variable: "r".into(),
                    start: "0".into(),
                    end: "Rows(m) - 1".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![Statement::new(
                        s_for_c,
                        StmtKind::For {
                            variable: "c".into(),
                            start: "0".into(),
                            end: "Cols(m) - 1".into(),
                            direction: ForDirection::Increasing,
                            step: "1".into(),
                            body: vec![Statement::new(
                                s_acc,
                                StmtKind::Assign {
                                    variable: "tot".into(),
                                    expression: "tot + m[r][c]".into(),
                                },
                            )],
                        },
                    )],
                },
            ),
        ];
        prog.functions.push(f_sum);

        let d_mat = prog.alloc_id();
        let d_vars = prog.alloc_id();
        let f_r = prog.alloc_id();
        let f_c = prog.alloc_id();
        let a_cell = prog.alloc_id();
        let a_call = prog.alloc_id();
        let o_line = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_mat,
                StmtKind::Declare {
                    names: vec!["grid".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "3".into(),
                    array_cols: "4".into(),
                },
            ),
            Statement::new(
                d_vars,
                StmtKind::Declare {
                    names: vec!["i".into(), "j".into(), "s".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                f_r,
                StmtKind::For {
                    variable: "i".into(),
                    start: "0".into(),
                    end: "Righe(grid) - 1".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![Statement::new(
                        f_c,
                        StmtKind::For {
                            variable: "j".into(),
                            start: "0".into(),
                            end: "Colonne(grid) - 1".into(),
                            direction: ForDirection::Increasing,
                            step: "1".into(),
                            body: vec![Statement::new(
                                a_cell,
                                StmtKind::Assign {
                                    variable: "grid[i][j]".into(),
                                    expression: "i * 4 + j + 1".into(),
                                },
                            )],
                        },
                    )],
                },
            ),
            Statement::new(
                a_call,
                StmtKind::Assign {
                    variable: "s".into(),
                    expression: "SommaMatrice(grid)".into(),
                },
            ),
            Statement::new(
                o_line,
                StmtKind::Output {
                    expression: "Rows(grid) & \"x\" & Cols(grid) & \"=\" & Size(grid) & \":\" & s"
                        .into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        let mut saw_matrix_in_callee_snapshot = false;
        loop {
            match interp.step(&prog) {
                StepResult::Continue => {
                    let snap = interp.call_stack_snapshot();
                    if snap.len() == 2
                        && snap[1].function_name == "SommaMatrice"
                        && snap[1]
                            .locals
                            .iter()
                            .any(|(n, ty, _)| n == "m" && ty == "Intero[3][4]")
                    {
                        saw_matrix_in_callee_snapshot = true;
                    }
                }
                StepResult::Finished => break,
                other => panic!("Errore inatteso su matrice 2D: {other:?}"),
            }
        }
        assert!(saw_matrix_in_callee_snapshot);
        // Somma dei numeri da 1 a 12 = 78
        assert_eq!(interp.console.last().unwrap().text, "3x4=12:78");
    }

    #[test]
    fn matrix_and_array_out_of_bounds_report_runtime_errors() {
        // Scrittura fuori intervallo su riga della matrice 2x3
        let mut prog = Program::new();
        let d1 = prog.alloc_id();
        let a1 = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d1,
                StmtKind::Declare {
                    names: vec!["m".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "2".into(),
                    array_cols: "3".into(),
                },
            ),
            Statement::new(
                a1,
                StmtKind::Assign {
                    variable: "m[2][0]".into(),
                    expression: "99".into(),
                },
            ),
        ];
        let mut interp = Interpreter::start(&prog);
        let mut err = None;
        loop {
            match interp.step(&prog) {
                StepResult::Continue => {}
                StepResult::Error(e) => {
                    err = Some(e);
                    break;
                }
                StepResult::Finished => break,
                other => panic!("Esito inatteso: {other:?}"),
            }
        }
        let err_msg = err.expect("Atteso errore fuori intervallo su m[2][0]");
        assert!(err_msg.contains("fuori intervallo"));
        assert!(interp.finished);
        assert!(interp.error.is_some());
        assert_eq!(interp.console.last().unwrap().kind, ConsoleKind::Error);

        // Lettura fuori intervallo su colonna della matrice 2x3
        let mut prog2 = Program::new();
        let d2 = prog2.alloc_id();
        let o2 = prog2.alloc_id();
        prog2.functions[0].body = vec![
            Statement::new(
                d2,
                StmtKind::Declare {
                    names: vec!["m".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "2".into(),
                    array_cols: "3".into(),
                },
            ),
            Statement::new(
                o2,
                StmtKind::Output {
                    expression: "m[0][3]".into(),
                    newline: true,
                },
            ),
        ];
        let mut interp2 = Interpreter::start(&prog2);
        let mut err2 = None;
        while !interp2.finished {
            if let StepResult::Error(e) = interp2.step(&prog2) {
                err2 = Some(e);
            }
        }
        assert!(err2.unwrap().contains("fuori intervallo"));

        // Indice negativo su matrice e array
        let mut prog3 = Program::new();
        let d3 = prog3.alloc_id();
        let a3 = prog3.alloc_id();
        prog3.functions[0].body = vec![
            Statement::new(
                d3,
                StmtKind::Declare {
                    names: vec!["v".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "3".into(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a3,
                StmtKind::Assign {
                    variable: "v[-1]".into(),
                    expression: "5".into(),
                },
            ),
        ];
        let mut interp3 = Interpreter::start(&prog3);
        let mut err3 = None;
        while !interp3.finished {
            if let StepResult::Error(e) = interp3.step(&prog3) {
                err3 = Some(e);
            }
        }
        assert!(err3.unwrap().contains("negativo"));
    }

    #[test]
    fn infinite_loop_hits_step_limit_and_reports_error() {
        let mut prog = Program::new();
        let w = prog.alloc_id();
        let a = prog.alloc_id();
        prog.functions[0].body = vec![Statement::new(
            w,
            StmtKind::While {
                condition: "true".into(),
                body: vec![Statement::new(
                    a,
                    StmtKind::Assign {
                        variable: "x".into(),
                        expression: "1".into(),
                    },
                )],
            },
        )];

        let mut interp = Interpreter::start(&prog);
        let mut err = None;
        while !interp.finished {
            if let StepResult::Error(e) = interp.step(&prog) {
                err = Some(e);
            }
        }
        let msg = err.expect("Atteso errore di limite passaggi su ciclo infinito");
        assert!(msg.contains("100.000"));
        assert!(interp.steps > 100_000);
        assert!(interp.finished);
        assert_eq!(interp.error.as_deref(), Some(msg.as_str()));
        assert_eq!(interp.console.last().unwrap().kind, ConsoleKind::Error);
    }

    #[test]
    fn infinite_recursion_hits_stack_overflow_guard() {
        use crate::model::Parameter;

        // 1) Ricorsione infinita diretta
        let mut prog = Program::new();
        let mut f_inf = Function {
            name: "Boom".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "r".into(),
            body: Vec::new(),
        };
        let s1 = prog.alloc_id();
        f_inf.body.push(Statement::new(
            s1,
            StmtKind::Assign {
                variable: "r".into(),
                expression: "Boom(n + 1)".into(),
            },
        ));
        prog.functions.push(f_inf);
        let c1 = prog.alloc_id();
        prog.functions[0].body = vec![Statement::new(
            c1,
            StmtKind::Assign {
                variable: "x".into(),
                expression: "Boom(1)".into(),
            },
        )];
        let mut interp = Interpreter::start(&prog);
        let mut err = None;
        while !interp.finished {
            if let StepResult::Error(e) = interp.step(&prog) {
                err = Some(e);
            }
        }
        assert!(err.unwrap().contains("Stack Overflow"));

        // 2) Ricorsione infinita dentro un'espressione `1 + Boom2(n + 1)`
        let mut prog2 = Program::new();
        let mut f_inf2 = Function {
            name: "Boom2".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "r".into(),
            body: Vec::new(),
        };
        let s2 = prog2.alloc_id();
        f_inf2.body.push(Statement::new(
            s2,
            StmtKind::Assign {
                variable: "r".into(),
                expression: "1 + Boom2(n + 1)".into(),
            },
        ));
        prog2.functions.push(f_inf2);
        let c2 = prog2.alloc_id();
        prog2.functions[0].body = vec![Statement::new(
            c2,
            StmtKind::Output {
                expression: "Boom2(1)".into(),
                newline: true,
            },
        )];
        let mut interp2 = Interpreter::start(&prog2);
        let mut err2 = None;
        while !interp2.finished {
            if let StepResult::Error(e) = interp2.step(&prog2) {
                err2 = Some(e);
            }
        }
        assert!(err2.unwrap().contains("Stack Overflow"));
    }

    #[test]
    fn runtime_errors_are_reported_cleanly() {
        let prog = Program::new();
        let mut interp = Interpreter::start(&prog);
        assert!(interp
            .eval_expr("10 / 0", &prog)
            .unwrap_err()
            .contains("Divisione per zero"));
        assert!(interp
            .eval_expr("10 % 0", &prog)
            .unwrap_err()
            .contains("Modulo per zero"));
        assert!(interp
            .eval_expr("Sqrt(-4)", &prog)
            .unwrap_err()
            .contains("negativo"));
        assert!(interp
            .eval_expr("nonEsiste + 1", &prog)
            .unwrap_err()
            .contains("non è stata dichiarata"));
        assert!(interp
            .eval_expr("FunzioneIgnota(1)", &prog)
            .unwrap_err()
            .contains("sconosciuta"));

        // Variabile dichiarata ma non inizializzata
        let mut prog_uninit = Program::new();
        let d = prog_uninit.alloc_id();
        let o = prog_uninit.alloc_id();
        prog_uninit.functions[0].body = vec![
            Statement::new(
                d,
                StmtKind::Declare {
                    names: vec!["z".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                o,
                StmtKind::Output {
                    expression: "z + 1".into(),
                    newline: true,
                },
            ),
        ];
        let mut interp_u = Interpreter::start(&prog_uninit);
        let mut err_u = None;
        while !interp_u.finished {
            if let StepResult::Error(e) = interp_u.step(&prog_uninit) {
                err_u = Some(e);
            }
        }
        assert!(err_u.unwrap().contains("non ha ancora un valore"));
        assert_eq!(interp_u.console.last().unwrap().kind, ConsoleKind::Error);
    }

    #[derive(Clone, Debug, PartialEq)]
    struct ObservableState {
        call_stack: Vec<StackFrameSnapshot>,
        current_stmt_id: Option<usize>,
        current_func_idx: usize,
        console: Vec<ConsoleEntry>,
        trace_log: Vec<TraceRow>,
        last_written: Option<(String, TargetIndex)>,
        pending_input: Option<PendingInput>,
        steps: usize,
        finished: bool,
        error: Option<String>,
        turtle_x: f64,
        turtle_y: f64,
        turtle_angle_deg: f64,
        turtle_used: bool,
        turtle_segments: Vec<TurtleSegment>,
    }

    impl ObservableState {
        fn capture(interp: &Interpreter) -> Self {
            Self {
                call_stack: interp.call_stack_snapshot(),
                current_stmt_id: interp.current_stmt_id,
                current_func_idx: interp.current_func_idx,
                console: interp.console.clone(),
                trace_log: interp.trace_log.clone(),
                last_written: interp.last_written.clone(),
                pending_input: interp.pending_input.clone(),
                steps: interp.steps,
                finished: interp.finished,
                error: interp.error.clone(),
                turtle_x: interp.turtle.x,
                turtle_y: interp.turtle.y,
                turtle_angle_deg: interp.turtle.angle_deg,
                turtle_used: interp.turtle.used,
                turtle_segments: interp.turtle.segments.clone(),
            }
        }
    }

    #[test]
    fn time_travel_loop_if_matrix_console_and_rng_reverts_and_replays_identically() {
        let mut prog = Program::new();
        let d_mat = prog.alloc_id();
        let d_vars = prog.alloc_id();
        let a_sum = prog.alloc_id();
        let f_r = prog.alloc_id();
        let f_c = prog.alloc_id();
        let s_if = prog.alloc_id();
        let a_diag = prog.alloc_id();
        let a_off = prog.alloc_id();
        let a_acc = prog.alloc_id();
        let a_rnd = prog.alloc_id();
        let o_prefix = prog.alloc_id();
        let o_suffix = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_mat,
                StmtKind::Declare {
                    names: vec!["m".into()],
                    var_type: VarType::Integer,
                    is_array: true,
                    array_size: "2".into(),
                    array_cols: "2".into(),
                },
            ),
            Statement::new(
                d_vars,
                StmtKind::Declare {
                    names: vec!["r".into(), "c".into(), "tot".into(), "rnd".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a_sum,
                StmtKind::Assign {
                    variable: "tot".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                f_r,
                StmtKind::For {
                    variable: "r".into(),
                    start: "0".into(),
                    end: "1".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![Statement::new(
                        f_c,
                        StmtKind::For {
                            variable: "c".into(),
                            start: "0".into(),
                            end: "1".into(),
                            direction: ForDirection::Increasing,
                            step: "1".into(),
                            body: vec![
                                Statement::new(
                                    s_if,
                                    StmtKind::If {
                                        condition: "r == c".into(),
                                        true_branch: vec![Statement::new(
                                            a_diag,
                                            StmtKind::Assign {
                                                variable: "m[r][c]".into(),
                                                expression: "(r + 1) * 10".into(),
                                            },
                                        )],
                                        false_branch: vec![Statement::new(
                                            a_off,
                                            StmtKind::Assign {
                                                variable: "m[r][c]".into(),
                                                expression: "r + c".into(),
                                            },
                                        )],
                                    },
                                ),
                                Statement::new(
                                    a_acc,
                                    StmtKind::Assign {
                                        variable: "tot".into(),
                                        expression: "tot + m[r][c]".into(),
                                    },
                                ),
                            ],
                        },
                    )],
                },
            ),
            Statement::new(
                a_rnd,
                StmtKind::Assign {
                    variable: "rnd".into(),
                    expression: "Random(10000)".into(),
                },
            ),
            Statement::new(
                o_prefix,
                StmtKind::Output {
                    expression: "\"TOT=\"".into(),
                    newline: false,
                },
            ),
            Statement::new(
                o_suffix,
                StmtKind::Output {
                    expression: "tot & \",RND=\" & rnd".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        assert!(!interp.can_step_back());
        assert_eq!(interp.history_len(), 0);
        assert!(!interp.step_back());

        // Esecuzione in avanti registrando lo stato osservabile a ogni passo
        let mut timeline = vec![ObservableState::capture(&interp)];
        loop {
            match interp.step(&prog) {
                StepResult::Continue => timeline.push(ObservableState::capture(&interp)),
                StepResult::Finished => {
                    timeline.push(ObservableState::capture(&interp));
                    break;
                }
                other => panic!("Esito inatteso: {other:?}"),
            }
        }
        let final_state = timeline.last().unwrap().clone();
        assert!(final_state.finished);
        assert!(final_state
            .console
            .last()
            .unwrap()
            .text
            .starts_with("TOT=32,RND="));
        assert!(timeline.len() > 20 && timeline.len() < DEFAULT_HISTORY_CAPACITY);

        // Chiamare `step()` dopo `Finished` non deve aggiungere snapshot duplicati
        let hist_before_noop = interp.history_len();
        assert_eq!(interp.step(&prog), StepResult::Finished);
        assert_eq!(interp.history_len(), hist_before_noop);

        // Passo indietro completo fino allo stato iniziale, verificando ogni singolo passo
        for expected in timeline.iter().rev().skip(1) {
            assert!(interp.can_step_back());
            let prev_len = interp.history_len();
            assert!(interp.step_back());
            assert_eq!(interp.history_len(), prev_len - 1);
            assert_eq!(&ObservableState::capture(&interp), expected);
        }
        assert!(!interp.can_step_back());
        assert_eq!(interp.history_len(), 0);
        assert!(!interp.step_back());

        // Riesecuzione in avanti: deve produrre stato finale e valore Random() 100% identici
        let mut replay_timeline = vec![ObservableState::capture(&interp)];
        loop {
            match interp.step(&prog) {
                StepResult::Continue => replay_timeline.push(ObservableState::capture(&interp)),
                StepResult::Finished => {
                    replay_timeline.push(ObservableState::capture(&interp));
                    break;
                }
                other => panic!("Esito inatteso nel replay: {other:?}"),
            }
        }
        assert_eq!(replay_timeline, timeline);
        assert_eq!(ObservableState::capture(&interp), final_state);
    }

    #[test]
    fn time_travel_steps_back_across_input_submission() {
        let mut prog = Program::new();
        let d_n = prog.alloc_id();
        let i_n = prog.alloc_id();
        let a_res = prog.alloc_id();
        let o_res = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_n,
                StmtKind::Declare {
                    names: vec!["n".into(), "doppio".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                i_n,
                StmtKind::Input {
                    variable: "n".into(),
                },
            ),
            Statement::new(
                a_res,
                StmtKind::Assign {
                    variable: "doppio".into(),
                    expression: "n * 2".into(),
                },
            ),
            Statement::new(
                o_res,
                StmtKind::Output {
                    expression: "doppio".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        assert_eq!(interp.step(&prog), StepResult::Continue); // Declare
        let before_input_stmt = ObservableState::capture(&interp);

        assert_eq!(interp.step(&prog), StepResult::WaitingInput); // Input
        let waiting_state = ObservableState::capture(&interp);
        assert!(waiting_state.pending_input.is_some());
        let hist_at_wait = interp.history_len();

        // Chiamare `step()` in attesa di input o `submit_input` invalido non deve sporcare la cronologia
        assert_eq!(interp.step(&prog), StepResult::WaitingInput);
        assert_eq!(interp.history_len(), hist_at_wait);
        assert!(interp.submit_input("non_un_numero").is_err());
        assert_eq!(interp.history_len(), hist_at_wait);
        assert_eq!(ObservableState::capture(&interp), waiting_state);

        // Inserisce input valido "10" ed esegue un passo ulteriore
        interp.submit_input("10").unwrap();
        assert_eq!(interp.history_len(), hist_at_wait + 1);
        assert!(interp.pending_input.is_none());
        assert_eq!(interp.console.len(), 1);
        assert_eq!(interp.trace_log.len(), 1);
        assert_eq!(interp.last_written, Some(("n".into(), TargetIndex::Scalar)));

        assert_eq!(interp.step(&prog), StepResult::Continue); // doppio = n * 2 (= 20)
        assert_eq!(
            interp.call_stack[0].get("doppio").unwrap().value,
            Value::Integer(20)
        );

        // Torna indietro di 1 passo (prima di `doppio = n * 2`)
        assert!(interp.step_back());
        assert_eq!(
            interp.call_stack[0].get("doppio").unwrap().value,
            Value::Unassigned(VarType::Integer)
        );
        assert!(interp.pending_input.is_none());

        // Torna indietro di 1 altro passo: attraversa `submit_input` e rientra pulito in `WaitingInput`
        assert!(interp.step_back());
        assert_eq!(ObservableState::capture(&interp), waiting_state);
        assert!(interp.pending_input.is_some());
        assert!(interp.console.is_empty());
        assert!(interp.trace_log.is_empty());
        assert_eq!(interp.last_written, None);
        assert_eq!(interp.step(&prog), StepResult::WaitingInput);

        // Torna indietro ancora una volta prima del blocco `Input`, poi riprende in avanti
        assert!(interp.step_back());
        assert_eq!(ObservableState::capture(&interp), before_input_stmt);
        assert!(interp.pending_input.is_none());

        assert_eq!(interp.step(&prog), StepResult::WaitingInput);
        interp.submit_input("25").unwrap();
        while !interp.finished {
            match interp.step(&prog) {
                StepResult::Continue | StepResult::Finished => {}
                other => panic!("Esito inatteso dopo nuovo input: {other:?}"),
            }
        }
        assert_eq!(interp.console.last().unwrap().text, "50");
    }

    #[test]
    fn time_travel_steps_back_across_recursive_function_calls() {
        use crate::model::Parameter;

        let mut prog = Program::new();
        let mut f_fact = Function {
            name: "Fattoriale".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: Vec::new(),
        };
        let s_if = prog.alloc_id();
        let s_base = prog.alloc_id();
        let s_decl = prog.alloc_id();
        let s_rec = prog.alloc_id();
        let s_mul = prog.alloc_id();
        f_fact.body.push(Statement::new(
            s_if,
            StmtKind::If {
                condition: "n <= 1".into(),
                true_branch: vec![Statement::new(
                    s_base,
                    StmtKind::Assign {
                        variable: "ris".into(),
                        expression: "1".into(),
                    },
                )],
                false_branch: vec![
                    Statement::new(
                        s_decl,
                        StmtKind::Declare {
                            names: vec!["sub".into()],
                            var_type: VarType::Integer,
                            is_array: false,
                            array_size: String::new(),
                            array_cols: String::new(),
                        },
                    ),
                    Statement::new(
                        s_rec,
                        StmtKind::Assign {
                            variable: "sub".into(),
                            expression: "Fattoriale(n - 1)".into(),
                        },
                    ),
                    Statement::new(
                        s_mul,
                        StmtKind::Assign {
                            variable: "ris".into(),
                            expression: "n * sub".into(),
                        },
                    ),
                ],
            },
        ));
        prog.functions.push(f_fact);

        let d_ans = prog.alloc_id();
        let a_call = prog.alloc_id();
        let o_res = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_ans,
                StmtKind::Declare {
                    names: vec!["ans".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a_call,
                StmtKind::Assign {
                    variable: "ans".into(),
                    expression: "Fattoriale(5)".into(),
                },
            ),
            Statement::new(
                o_res,
                StmtKind::Output {
                    expression: "ans".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&prog);
        let mut snapshots = vec![interp.call_stack_snapshot()];
        let mut peak_idx = 0usize;
        let mut peak_depth = 1usize;

        loop {
            match interp.step(&prog) {
                StepResult::Continue => {
                    let snap = interp.call_stack_snapshot();
                    if snap.len() > peak_depth {
                        peak_depth = snap.len();
                        peak_idx = snapshots.len();
                    }
                    snapshots.push(snap);
                }
                StepResult::Finished => {
                    snapshots.push(interp.call_stack_snapshot());
                    break;
                }
                other => panic!("Esito inatteso in Fattoriale(5): {other:?}"),
            }
        }
        assert_eq!(peak_depth, 6);
        assert_eq!(interp.console.last().unwrap().text, "120");
        assert_eq!(interp.call_stack_snapshot().len(), 1);

        // Step back da Finished risalendo attraverso lo srotolamento ricorsivo fino al picco e poi a Main
        for idx in (0..snapshots.len() - 1).rev() {
            assert!(interp.step_back());
            assert_eq!(interp.call_stack_snapshot(), snapshots[idx]);
            if idx == peak_idx {
                assert_eq!(interp.call_stack_snapshot().len(), 6);
                assert_eq!(interp.current_func_idx, 1);
            }
        }
        assert!(!interp.can_step_back());
        assert_eq!(interp.call_stack_snapshot().len(), 1);
        assert_eq!(interp.current_func_idx, 0);

        // Avanza di nuovo fino al termine e verifica che il risultato sia identico
        while !interp.finished {
            match interp.step(&prog) {
                StepResult::Continue | StepResult::Finished => {}
                other => panic!("Esito inatteso nel replay ricorsivo: {other:?}"),
            }
        }
        assert_eq!(interp.console.last().unwrap().text, "120");
    }

    #[test]
    fn time_travel_ring_buffer_caps_at_300_and_supports_without_history() {
        let mut prog = Program::new();
        let d_i = prog.alloc_id();
        let a_s = prog.alloc_id();
        let f_loop = prog.alloc_id();
        let a_add = prog.alloc_id();
        let o_sum = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_i,
                StmtKind::Declare {
                    names: vec!["i".into(), "s".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a_s,
                StmtKind::Assign {
                    variable: "s".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                f_loop,
                StmtKind::For {
                    variable: "i".into(),
                    start: "1".into(),
                    end: "250".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: vec![Statement::new(
                        a_add,
                        StmtKind::Assign {
                            variable: "s".into(),
                            expression: "s + i".into(),
                        },
                    )],
                },
            ),
            Statement::new(
                o_sum,
                StmtKind::Output {
                    expression: "s".into(),
                    newline: true,
                },
            ),
        ];

        // 250 iterazioni del ciclo For eseguono > 500 passaggi totali
        let mut interp = Interpreter::start(&prog);
        let mut total_steps = 0usize;
        while !interp.finished {
            match interp.step(&prog) {
                StepResult::Continue | StepResult::Finished => {
                    total_steps += 1;
                    assert!(interp.history_len() <= DEFAULT_HISTORY_CAPACITY);
                }
                other => panic!("Esito inatteso nel test ring buffer: {other:?}"),
            }
        }
        assert!(total_steps > DEFAULT_HISTORY_CAPACITY + 100);
        assert_eq!(interp.history_len(), DEFAULT_HISTORY_CAPACITY);
        assert_eq!(interp.console.last().unwrap().text, "31375");

        // Deve poter tornare indietro esattamente 300 volte e poi restituire false
        let mut back_count = 0usize;
        while interp.step_back() {
            back_count += 1;
        }
        assert_eq!(back_count, DEFAULT_HISTORY_CAPACITY);
        assert!(!interp.can_step_back());
        assert_eq!(interp.history_len(), 0);
        assert!(!interp.step_back());
        assert!(!interp.finished);

        // Riprendere l'esecuzione in avanti deve comunque raggiungere lo stesso risultato finale
        while !interp.finished {
            match interp.step(&prog) {
                StepResult::Continue | StepResult::Finished => {}
                other => panic!("Esito inatteso dopo 300 step_back: {other:?}"),
            }
        }
        assert_eq!(interp.console.last().unwrap().text, "31375");

        // Verifica modalità headless `start_without_history`
        let mut fast = Interpreter::start_without_history(&prog);
        while !fast.finished {
            match fast.step(&prog) {
                StepResult::Continue | StepResult::Finished => {
                    assert_eq!(fast.history_len(), 0);
                    assert!(!fast.can_step_back());
                }
                other => panic!("Esito inatteso senza cronologia: {other:?}"),
            }
        }
        assert!(!fast.step_back());
        assert_eq!(fast.console.last().unwrap().text, "31375");
    }

    #[test]
    fn time_travel_reverts_turtle_and_runtime_error_state() {
        // 1) Grafica Tartaruga
        let turtle_prog = Program::example_turtle_star();
        let mut interp = Interpreter::start(&turtle_prog);
        let mut before_finish = None;
        while !interp.finished {
            let snap = ObservableState::capture(&interp);
            match interp.step(&turtle_prog) {
                StepResult::Continue => {}
                StepResult::Finished => {
                    before_finish = Some(snap);
                    break;
                }
                other => panic!("Esito inatteso tartaruga: {other:?}"),
            }
        }
        assert_eq!(interp.turtle.segments.len(), 36);
        let final_segments = interp.turtle.segments.clone();

        // Torna indietro di 10 passi e verifica che i segmenti della tartaruga diminuiscano
        assert!(interp.step_back());
        assert_eq!(ObservableState::capture(&interp), before_finish.unwrap());
        for _ in 0..9 {
            assert!(interp.step_back());
        }
        assert!(interp.turtle.segments.len() < 36);

        // Torna in avanti e verifica segmenti finali identici
        while !interp.finished {
            assert!(!matches!(interp.step(&turtle_prog), StepResult::Error(_)));
        }
        assert_eq!(interp.turtle.segments, final_segments);

        // 2) Ripristino pulito da errore a runtime (divisione per zero)
        let mut err_prog = Program::new();
        let d = err_prog.alloc_id();
        let a = err_prog.alloc_id();
        let bad = err_prog.alloc_id();
        err_prog.functions[0].body = vec![
            Statement::new(
                d,
                StmtKind::Declare {
                    names: vec!["x".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a,
                StmtKind::Assign {
                    variable: "x".into(),
                    expression: "10".into(),
                },
            ),
            Statement::new(
                bad,
                StmtKind::Output {
                    expression: "x / 0".into(),
                    newline: true,
                },
            ),
        ];

        let mut ei = Interpreter::start(&err_prog);
        assert_eq!(ei.step(&err_prog), StepResult::Continue);
        assert_eq!(ei.step(&err_prog), StepResult::Continue);
        let state_before_error = ObservableState::capture(&ei);
        assert!(matches!(ei.step(&err_prog), StepResult::Error(_)));
        assert!(ei.finished);
        assert!(ei.error.is_some());
        assert_eq!(ei.console.last().unwrap().kind, ConsoleKind::Error);

        assert!(ei.step_back());
        assert_eq!(ObservableState::capture(&ei), state_before_error);
        assert!(!ei.finished);
        assert!(ei.error.is_none());
        assert!(ei.console.is_empty());
    }

    #[test]
    fn file_io_write_read_eof_and_time_travel_step_back() {
        let mut p = Program::new();
        p.functions[0].body = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["x".into(), "somma".into()],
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
                StmtKind::Open {
                    expression: "\"numeri.txt\"".into(),
                    mode: FileMode::Write,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Write {
                    expression: "10".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Write {
                    expression: "20".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Write {
                    expression: "12".into(),
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::Close),
            Statement::new(
                p.alloc_id(),
                StmtKind::Open {
                    expression: "\"numeri.txt\"".into(),
                    mode: FileMode::Read,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::While {
                    condition: "!EOF()".into(),
                    body: vec![
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Read {
                                variable: "x".into(),
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Assign {
                                variable: "somma".into(),
                                expression: "somma + x".into(),
                            },
                        ),
                    ],
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::Close),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "somma".into(),
                    newline: true,
                },
            ),
        ];

        let mut interp = Interpreter::start(&p);
        // Step through Write("10") and Write("20")
        for _ in 0..5 {
            assert_eq!(interp.step(&p), StepResult::Continue);
        }
        assert_eq!(
            interp.virtual_files_snapshot(),
            vec![("numeri.txt".to_string(), "10\n20\n".to_string())]
        );

        // Step back once: "20\n" write must be undone cleanly!
        assert!(interp.step_back());
        assert_eq!(
            interp.virtual_files_snapshot(),
            vec![("numeri.txt".to_string(), "10\n".to_string())]
        );

        // Run to completion and verify sum == 42 and file content
        while !interp.finished {
            match interp.step(&p) {
                StepResult::Continue | StepResult::Finished => {}
                other => panic!("Esito inatteso File I/O: {other:?}"),
            }
        }
        assert_eq!(interp.console.last().unwrap().text, "42");
        assert_eq!(
            interp.virtual_files_snapshot(),
            vec![("numeri.txt".to_string(), "10\n20\n12\n".to_string())]
        );

        // Step back into the Read loop and re-run to verify cursor + EOF() rollback
        for _ in 0..6 {
            assert!(interp.step_back());
        }
        assert!(!interp.finished);
        while !interp.finished {
            match interp.step(&p) {
                StepResult::Continue | StepResult::Finished => {}
                other => panic!("Esito inatteso replay File I/O: {other:?}"),
            }
        }
        assert_eq!(interp.console.last().unwrap().text, "42");
    }

    #[test]
    fn file_io_preloaded_virtual_file_and_missing_file_error() {
        let mut p = Program::new();
        p.functions[0].body = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["riga".into()],
                    var_type: VarType::String,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Open {
                    expression: "\"input.txt\"".into(),
                    mode: FileMode::Read,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::While {
                    condition: "!EOF()".into(),
                    body: vec![
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Read {
                                variable: "riga".into(),
                            },
                        ),
                        Statement::new(
                            p.alloc_id(),
                            StmtKind::Output {
                                expression: "riga".into(),
                                newline: true,
                            },
                        ),
                    ],
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::Close),
        ];

        // Missing file returns runtime error
        let mut missing_interp = Interpreter::start(&p);
        assert_eq!(missing_interp.step(&p), StepResult::Continue);
        assert!(matches!(missing_interp.step(&p), StepResult::Error(_)));

        // Preloaded virtual file succeeds
        let mut interp = Interpreter::start(&p);
        interp.set_virtual_file("input.txt".into(), "ciao\nmondo\n".into());
        while !interp.finished {
            match interp.step(&p) {
                StepResult::Continue | StepResult::Finished => {}
                other => panic!("Esito inatteso preloaded virtual file: {other:?}"),
            }
        }
        let outputs: Vec<&str> = interp.console.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(outputs, vec!["ciao", "mondo"]);
    }
}
