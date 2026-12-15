use crate::eval::{ConsoleKind, Interpreter, StepResult};
use crate::model::Program;
use serde_json::{json, Value};

#[derive(Clone, Debug)]
pub struct TestCase {
    pub name: String,
    pub inputs: Vec<String>,
    /// Tutte queste sottostringhe devono comparire nell'output complessivo (case-insensitive).
    pub expected_contains: Vec<String>,
    /// Se impostato, l'ultima riga prodotta in Console deve coincidere (trimmed, case-insensitive).
    pub expected_last_line: Option<String>,
}

/// Opzioni estese Auto-Grader v2 associate a un singolo `TestCase`.
#[derive(Clone, Debug, PartialEq)]
pub struct TestCaseOptions {
    /// Peso del caso di test nel punteggio ponderato (default `1.0`, deve essere > 0.0).
    pub weight: f64,
    /// Tolleranza numerica opzionale (`|actual - expected| <= tol`) per confronti con valori `Real`.
    pub numeric_tolerance: Option<f64>,
    /// Se impostato, l'output multilinea normalizzato e trimmato deve coincidere esattamente.
    pub expected_exact: Option<String>,
    /// Se impostato, l'output normalizzato deve soddisfare il pattern glob/wildcard + classi/ancore.
    pub expected_pattern: Option<String>,
}

impl Default for TestCaseOptions {
    fn default() -> Self {
        Self {
            weight: 1.0,
            numeric_tolerance: None,
            expected_exact: None,
            expected_pattern: None,
        }
    }
}

impl TestCaseOptions {
    /// Restituisce un peso sempre valido (`> 0.0` e finito), ripiegando su `1.0`.
    pub fn effective_weight(&self) -> f64 {
        if self.weight.is_finite() && self.weight > 0.0 {
            self.weight
        } else {
            1.0
        }
    }

    fn effective_tolerance(&self) -> Option<f64> {
        self.numeric_tolerance
            .filter(|t| t.is_finite() && *t >= 0.0)
    }
}

#[derive(Clone, Debug)]
pub struct TestSuite {
    pub title: String,
    pub cases: Vec<TestCase>,
    /// Opzioni Auto-Grader v2 parallele a `cases` (serializzate inline in `.fctest.json`).
    pub case_options: Vec<TestCaseOptions>,
}

#[derive(Clone, Debug)]
pub struct CaseResult {
    pub name: String,
    pub passed: bool,
    pub actual_output: String,
    pub reason: String,
    #[allow(dead_code)]
    pub weight: f64,
    #[allow(dead_code)]
    pub earned_points: f64,
}

impl CaseResult {
    #[allow(dead_code)]
    pub fn score_percent(&self) -> f64 {
        if self.weight > 0.0 && self.weight.is_finite() {
            (self.earned_points / self.weight) * 100.0
        } else if self.passed {
            100.0
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug)]
pub struct SuiteReport {
    pub passed: usize,
    pub total: usize,
    #[allow(dead_code)]
    pub earned_points: f64,
    #[allow(dead_code)]
    pub max_points: f64,
    pub results: Vec<CaseResult>,
}

impl SuiteReport {
    #[allow(dead_code)]
    pub fn score_percent(&self) -> f64 {
        if self.max_points > 0.0 && self.max_points.is_finite() {
            (self.earned_points / self.max_points) * 100.0
        } else if self.total > 0 {
            (self.passed as f64 / self.total as f64) * 100.0
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug)]
pub struct StudentGradeRow {
    pub file: String,
    pub passed: usize,
    pub total: usize,
    pub error: Option<String>,
}

impl StudentGradeRow {
    #[allow(dead_code)]
    pub fn score_percent(&self) -> f64 {
        if self.error.is_some() || self.total == 0 {
            0.0
        } else {
            (self.passed as f64 / self.total as f64) * 100.0
        }
    }
}

/// Riga di valutazione studente estesa con punteggio ponderato e dettaglio per caso.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct WeightedStudentGradeRow {
    pub file: String,
    pub passed: usize,
    pub total: usize,
    pub earned_points: f64,
    pub max_points: f64,
    pub error: Option<String>,
    pub results: Vec<CaseResult>,
}

#[allow(dead_code)]
impl WeightedStudentGradeRow {
    pub fn from_report(file: impl Into<String>, report: &SuiteReport) -> Self {
        Self {
            file: file.into(),
            passed: report.passed,
            total: report.total,
            earned_points: report.earned_points,
            max_points: report.max_points,
            error: None,
            results: report.results.clone(),
        }
    }

    pub fn from_error(
        file: impl Into<String>,
        suite: &TestSuite,
        error: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            passed: 0,
            total: suite.cases.len(),
            earned_points: 0.0,
            max_points: suite.max_points(),
            error: Some(error.into()),
            results: Vec::new(),
        }
    }

    pub fn from_row(row: &StudentGradeRow) -> Self {
        Self {
            file: row.file.clone(),
            passed: row.passed,
            total: row.total,
            earned_points: if row.error.is_some() {
                0.0
            } else {
                row.passed as f64
            },
            max_points: row.total as f64,
            error: row.error.clone(),
            results: Vec::new(),
        }
    }

    pub fn score_percent(&self) -> f64 {
        if self.error.is_some() {
            0.0
        } else if self.max_points > 0.0 && self.max_points.is_finite() {
            (self.earned_points / self.max_points) * 100.0
        } else if self.total > 0 {
            (self.passed as f64 / self.total as f64) * 100.0
        } else {
            0.0
        }
    }

    pub fn to_basic_row(&self) -> StudentGradeRow {
        StudentGradeRow {
            file: self.file.clone(),
            passed: self.passed,
            total: self.total,
            error: self.error.clone(),
        }
    }
}

impl TestSuite {
    pub fn empty() -> Self {
        Self {
            title: "Suite di test".into(),
            cases: vec![TestCase {
                name: "Test 1".into(),
                inputs: vec!["5".into()],
                expected_contains: vec!["15".into()],
                expected_last_line: None,
            }],
            case_options: vec![TestCaseOptions::default()],
        }
    }

    /// Restituisce le opzioni v2 del caso all'indice `idx` (default se mancanti).
    pub fn case_options(&self, idx: usize) -> TestCaseOptions {
        self.case_options.get(idx).cloned().unwrap_or_default()
    }

    /// Restituisce un riferimento mutabile alle opzioni v2 del caso `idx`, estendendo il vettore se necessario.
    #[allow(dead_code)]
    pub fn case_options_mut(&mut self, idx: usize) -> &mut TestCaseOptions {
        if self.case_options.len() <= idx {
            self.case_options
                .resize_with(idx + 1, TestCaseOptions::default);
        }
        &mut self.case_options[idx]
    }

    /// Aggiunge un `TestCase` mantenendo allineate le sue `TestCaseOptions`.
    #[allow(dead_code)]
    pub fn add_case_with_options(&mut self, case: TestCase, mut options: TestCaseOptions) {
        if self.case_options.len() < self.cases.len() {
            self.case_options
                .resize_with(self.cases.len(), TestCaseOptions::default);
        }
        options.weight = options.effective_weight();
        options.numeric_tolerance = options.effective_tolerance();
        self.cases.push(case);
        self.case_options.push(options);
    }

    /// Rimuove il caso all'indice `idx` insieme alle sue opzioni v2.
    #[allow(dead_code)]
    pub fn remove_case(&mut self, idx: usize) -> Option<(TestCase, TestCaseOptions)> {
        if idx >= self.cases.len() {
            return None;
        }
        let case = self.cases.remove(idx);
        let opts = if idx < self.case_options.len() {
            self.case_options.remove(idx)
        } else {
            TestCaseOptions::default()
        };
        Some((case, opts))
    }

    /// Somma dei pesi di tutti i casi della suite.
    #[allow(dead_code)]
    pub fn max_points(&self) -> f64 {
        (0..self.cases.len())
            .map(|idx| self.case_options(idx).effective_weight())
            .sum()
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let root: Value =
            serde_json::from_str(text).map_err(|e| format!("JSON test suite non valido: {e}"))?;
        let title = root
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("Suite di test")
            .to_string();
        let arr = root
            .get("cases")
            .and_then(Value::as_array)
            .ok_or("Campo 'cases' (array) mancante nel file .fctest.json.")?;
        let mut cases = Vec::with_capacity(arr.len());
        let mut case_options = Vec::with_capacity(arr.len());
        for (idx, item) in arr.iter().enumerate() {
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| format!("Test {}", idx + 1));
            let inputs = item
                .get("inputs")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|v| match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let expected_contains = item
                .get("expected_contains")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|v| match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let expected_last_line = item
                .get("expected_last_line")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            let weight = match item.get("weight") {
                None | Some(Value::Null) => 1.0,
                Some(v) => match v.as_f64() {
                    Some(w) if w.is_finite() && w > 0.0 => w,
                    _ => {
                        return Err(format!(
                            "Campo 'weight' non valido nel caso '{name}': deve essere un numero > 0."
                        ));
                    }
                },
            };

            let numeric_tolerance = match item.get("numeric_tolerance") {
                None | Some(Value::Null) => None,
                Some(v) => match v.as_f64() {
                    Some(t) if t.is_finite() && t >= 0.0 => Some(t),
                    _ => {
                        return Err(format!(
                            "Campo 'numeric_tolerance' non valido nel caso '{name}': deve essere un numero >= 0."
                        ));
                    }
                },
            };

            let expected_exact = match item.get("expected_exact") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.clone()),
                Some(_) => {
                    return Err(format!(
                        "Campo 'expected_exact' non valido nel caso '{name}': deve essere una stringa."
                    ));
                }
            };

            let expected_pattern = match item.get("expected_pattern") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) if s.is_empty() => None,
                Some(Value::String(s)) => Some(s.clone()),
                Some(_) => {
                    return Err(format!(
                        "Campo 'expected_pattern' non valido nel caso '{name}': deve essere una stringa."
                    ));
                }
            };

            cases.push(TestCase {
                name,
                inputs,
                expected_contains,
                expected_last_line,
            });
            case_options.push(TestCaseOptions {
                weight,
                numeric_tolerance,
                expected_exact,
                expected_pattern,
            });
        }
        Ok(Self {
            title,
            cases,
            case_options,
        })
    }

    pub fn to_json_pretty(&self) -> String {
        let cases_json: Vec<Value> = self
            .cases
            .iter()
            .enumerate()
            .map(|(idx, c)| {
                let opts = self.case_options(idx);
                let mut obj = json!({
                    "name": c.name,
                    "inputs": c.inputs,
                    "expected_contains": c.expected_contains,
                });
                if let Some(last) = &c.expected_last_line {
                    if !last.trim().is_empty() {
                        obj["expected_last_line"] = Value::String(last.clone());
                    }
                }
                let w = opts.effective_weight();
                if (w - 1.0).abs() > f64::EPSILON {
                    obj["weight"] = json!(w);
                }
                if let Some(tol) = opts.effective_tolerance() {
                    obj["numeric_tolerance"] = json!(tol);
                }
                if let Some(exact) = &opts.expected_exact {
                    obj["expected_exact"] = Value::String(exact.clone());
                }
                if let Some(pat) = &opts.expected_pattern {
                    if !pat.is_empty() {
                        obj["expected_pattern"] = Value::String(pat.clone());
                    }
                }
                obj
            })
            .collect();
        let root = json!({
            "title": self.title,
            "cases": cases_json,
        });
        serde_json::to_string_pretty(&root).unwrap_or_default()
    }
}

/// Esegue tutti i casi di test di una `TestSuite` su un `Program` con limite anti-loop infinito.
pub fn run_test_suite(program: &Program, suite: &TestSuite) -> SuiteReport {
    let mut results = Vec::with_capacity(suite.cases.len());
    let mut passed = 0usize;
    let mut earned_points = 0.0f64;
    let mut max_points = 0.0f64;

    for (idx, case) in suite.cases.iter().enumerate() {
        let opts = suite.case_options(idx);
        let res = run_single_case(program, case, &opts);
        if res.passed {
            passed += 1;
        }
        earned_points += res.earned_points;
        max_points += res.weight;
        results.push(res);
    }

    SuiteReport {
        passed,
        total: suite.cases.len(),
        earned_points,
        max_points,
        results,
    }
}

fn run_single_case(program: &Program, case: &TestCase, opts: &TestCaseOptions) -> CaseResult {
    const MAX_STEPS: usize = 50_000;
    let weight = opts.effective_weight();
    let fail = |actual_output: String, reason: String| CaseResult {
        name: case.name.clone(),
        passed: false,
        actual_output,
        reason,
        weight,
        earned_points: 0.0,
    };

    let mut interp = Interpreter::start(program);
    let mut input_idx = 0usize;

    loop {
        if interp.steps >= MAX_STEPS {
            return fail(
                collect_output(&interp),
                format!("Interrotto dopo {MAX_STEPS} passi (possibile ciclo infinito)."),
            );
        }
        match interp.step(program) {
            StepResult::Continue | StepResult::BreakpointHit(_) => {}
            StepResult::WaitingInput => {
                let Some(raw) = case.inputs.get(input_idx) else {
                    return fail(
                        collect_output(&interp),
                        format!(
                            "Input mancante: il diagramma ha richiesto più di {} valori.",
                            case.inputs.len()
                        ),
                    );
                };
                input_idx += 1;
                if let Err(e) = interp.submit_input(raw) {
                    return fail(
                        collect_output(&interp),
                        format!("Input '{raw}' rifiutato: {e}"),
                    );
                }
            }
            StepResult::Finished => break,
            StepResult::Error(e) => {
                return fail(collect_output(&interp), format!("Errore a runtime: {e}"));
            }
        }
    }

    let lines: Vec<String> = interp
        .console
        .iter()
        .filter(|c| c.kind == ConsoleKind::Output)
        .map(|c| c.text.trim().to_string())
        .collect();
    let full_output = lines.join("\n");
    let normalized_output = normalize_multiline(&full_output);
    let full_lower = full_output.to_ascii_lowercase();
    let tol = opts.effective_tolerance();

    for expected in &case.expected_contains {
        if let Some(tol) = tol {
            if let Some(exp_num) = parse_finite_f64(expected) {
                let nums = extract_numeric_tokens(&full_output);
                if !nums.iter().any(|&a| (a - exp_num).abs() <= tol) {
                    let detail = nums
                        .iter()
                        .copied()
                        .min_by(|a, b| (a - exp_num).abs().total_cmp(&(b - exp_num).abs()))
                        .map(|n| format!("più vicino: {n}"))
                        .unwrap_or_else(|| "nessun numero nell'output".into());
                    return fail(
                        full_output,
                        format!("Valore numerico atteso {exp_num} (±{tol}) non trovato ({detail})"),
                    );
                }
                continue;
            }
        }
        if !full_lower.contains(&expected.trim().to_ascii_lowercase()) {
            return fail(full_output, format!("Output atteso mancante: '{expected}'"));
        }
    }

    if let Some(exp_last) = &case.expected_last_line {
        let actual_last = normalized_output.lines().last().unwrap_or("");
        let matched = if let Some(tol) = tol {
            lines_match_with_tolerance(actual_last, exp_last, tol, true)
        } else {
            actual_last.eq_ignore_ascii_case(exp_last.trim())
        };
        if !matched {
            let reason = if let Some(tol) = tol {
                format!("Ultima riga attesa '{exp_last}' (±{tol}), ottenuta '{actual_last}'")
            } else {
                format!("Ultima riga attesa '{exp_last}', ottenuta '{actual_last}'")
            };
            return fail(full_output, reason);
        }
    }

    if let Some(exp_exact) = &opts.expected_exact {
        let expected_norm = normalize_multiline(exp_exact);
        let matched = if normalized_output == expected_norm {
            true
        } else if let Some(tol) = tol {
            multiline_matches_with_tolerance(&normalized_output, &expected_norm, tol)
        } else {
            false
        };
        if !matched {
            return fail(
                full_output,
                format!("Output esatto atteso:\n{expected_norm}\nOttenuto:\n{normalized_output}"),
            );
        }
    }

    if let Some(pattern) = &opts.expected_pattern {
        if !pattern.is_empty() && !matches_pattern(&normalized_output, pattern) {
            return fail(
                full_output,
                format!("Output non corrisponde al pattern '{pattern}'"),
            );
        }
    }

    CaseResult {
        name: case.name.clone(),
        passed: true,
        actual_output: full_output,
        reason: "OK".into(),
        weight,
        earned_points: weight,
    }
}

fn collect_output(interp: &Interpreter) -> String {
    interp
        .console
        .iter()
        .filter(|c| c.kind == ConsoleKind::Output)
        .map(|c| c.text.trim().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn normalize_multiline(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
}

fn parse_finite_f64(s: &str) -> Option<f64> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|v| v.is_finite())
}

#[derive(Debug, PartialEq)]
enum LineSegment {
    Text(String),
    Num(f64),
}

/// Suddivide una stringa in segmenti testuali e token numerici (supporta segno, decimali e notazione scientifica).
fn tokenize_text_and_numbers(s: &str) -> Vec<LineSegment> {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut text_start = 0usize;
    let mut i = 0usize;

    while i < len {
        let prev_is_ident = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        let starts_signed_num = (bytes[i] == b'+' || bytes[i] == b'-')
            && !prev_is_ident
            && (bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
                || (bytes.get(i + 1) == Some(&b'.')
                    && bytes.get(i + 2).is_some_and(u8::is_ascii_digit)));
        let starts_unsigned_num = !prev_is_ident
            && (bytes[i].is_ascii_digit()
                || (bytes[i] == b'.'
                    && (i == 0 || bytes[i - 1] != b'.')
                    && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)));

        if starts_signed_num || starts_unsigned_num {
            let mut end = i;
            if bytes[end] == b'+' || bytes[end] == b'-' {
                end += 1;
            }
            while end < len && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end < len && bytes[end] == b'.' && bytes.get(end + 1).is_some_and(u8::is_ascii_digit)
            {
                end += 1;
                while end < len && bytes[end].is_ascii_digit() {
                    end += 1;
                }
            }
            if end < len && (bytes[end] == b'e' || bytes[end] == b'E') {
                let mut exp_end = end + 1;
                if exp_end < len && (bytes[exp_end] == b'+' || bytes[exp_end] == b'-') {
                    exp_end += 1;
                }
                if exp_end < len && bytes[exp_end].is_ascii_digit() {
                    while exp_end < len && bytes[exp_end].is_ascii_digit() {
                        exp_end += 1;
                    }
                    end = exp_end;
                }
            }

            if let Ok(val) = s[i..end].parse::<f64>() {
                if val.is_finite() {
                    if i > text_start {
                        out.push(LineSegment::Text(s[text_start..i].to_string()));
                    }
                    out.push(LineSegment::Num(val));
                    text_start = end;
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }

    if text_start < len {
        out.push(LineSegment::Text(s[text_start..].to_string()));
    }
    out
}

fn extract_numeric_tokens(text: &str) -> Vec<f64> {
    tokenize_text_and_numbers(text)
        .into_iter()
        .filter_map(|seg| match seg {
            LineSegment::Num(n) => Some(n),
            LineSegment::Text(_) => None,
        })
        .collect()
}

fn lines_match_with_tolerance(
    actual: &str,
    expected: &str,
    tol: f64,
    case_insensitive: bool,
) -> bool {
    let act = actual.trim();
    let exp = expected.trim();
    if case_insensitive {
        if act.eq_ignore_ascii_case(exp) {
            return true;
        }
    } else if act == exp {
        return true;
    }

    if let Some(exp_num) = parse_finite_f64(exp) {
        if let Some(act_num) = parse_finite_f64(act) {
            return (act_num - exp_num).abs() <= tol;
        }
        if case_insensitive {
            return extract_numeric_tokens(act)
                .iter()
                .any(|&a| (a - exp_num).abs() <= tol);
        }
        return false;
    }

    let act_segs = tokenize_text_and_numbers(act);
    let exp_segs = tokenize_text_and_numbers(exp);
    if act_segs.len() != exp_segs.len() {
        return false;
    }
    act_segs
        .iter()
        .zip(exp_segs.iter())
        .all(|(a, e)| match (a, e) {
            (LineSegment::Text(at), LineSegment::Text(et)) => {
                if case_insensitive {
                    at.eq_ignore_ascii_case(et)
                } else {
                    at == et
                }
            }
            (LineSegment::Num(an), LineSegment::Num(en)) => (an - en).abs() <= tol,
            _ => false,
        })
}

fn multiline_matches_with_tolerance(actual_norm: &str, expected_norm: &str, tol: f64) -> bool {
    let actual_lines: Vec<&str> = actual_norm.lines().collect();
    let expected_lines: Vec<&str> = expected_norm.lines().collect();
    if actual_lines.len() != expected_lines.len() {
        return false;
    }
    actual_lines
        .iter()
        .zip(expected_lines.iter())
        .all(|(a, e)| lines_match_with_tolerance(a, e, tol, false))
}

#[derive(Clone, Debug)]
enum ClassAtom {
    Single(char),
    Range(char, char),
    Digit,
    Word,
    Space,
}

#[derive(Clone, Debug)]
enum CharMatcher {
    Any,
    Literal(char),
    Digit,
    NotDigit,
    Word,
    NotWord,
    Space,
    NotSpace,
    Class {
        negated: bool,
        atoms: Vec<ClassAtom>,
    },
}

impl CharMatcher {
    fn matches(&self, ch: char) -> bool {
        match self {
            Self::Any => true,
            Self::Literal(c) => ch == *c,
            Self::Digit => ch.is_ascii_digit(),
            Self::NotDigit => !ch.is_ascii_digit(),
            Self::Word => ch.is_ascii_alphanumeric() || ch == '_',
            Self::NotWord => !(ch.is_ascii_alphanumeric() || ch == '_'),
            Self::Space => ch.is_whitespace(),
            Self::NotSpace => !ch.is_whitespace(),
            Self::Class { negated, atoms } => {
                let hit = atoms.iter().any(|atom| match atom {
                    ClassAtom::Single(c) => ch == *c,
                    ClassAtom::Range(lo, hi) => ch >= *lo && ch <= *hi,
                    ClassAtom::Digit => ch.is_ascii_digit(),
                    ClassAtom::Word => ch.is_ascii_alphanumeric() || ch == '_',
                    ClassAtom::Space => ch.is_whitespace(),
                });
                if *negated {
                    !hit
                } else {
                    hit
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
enum PatternToken {
    Single(CharMatcher),
    Optional(CharMatcher),
    ZeroOrMore(CharMatcher),
    OneOrMore(CharMatcher),
}

struct CompiledPattern {
    anchor_start: bool,
    anchor_end: bool,
    tokens: Vec<PatternToken>,
}

fn compile_pattern(pattern: &str) -> CompiledPattern {
    let chars: Vec<char> = pattern.chars().collect();
    let len = chars.len();
    let mut i = 0usize;
    let mut anchor_start = false;
    let mut anchor_end = false;

    if len > 0 && chars[0] == '^' {
        anchor_start = true;
        i = 1;
    }

    let mut tokens = Vec::new();
    while i < len {
        if chars[i] == '$' && i + 1 == len {
            anchor_end = true;
            break;
        }

        let (matcher, is_quantifiable_class) = match chars[i] {
            '\\' => {
                i += 1;
                if i >= len {
                    (CharMatcher::Literal('\\'), false)
                } else {
                    let esc = chars[i];
                    i += 1;
                    match esc {
                        'd' => (CharMatcher::Digit, true),
                        'D' => (CharMatcher::NotDigit, true),
                        'w' => (CharMatcher::Word, true),
                        'W' => (CharMatcher::NotWord, true),
                        's' => (CharMatcher::Space, true),
                        'S' => (CharMatcher::NotSpace, true),
                        'n' => (CharMatcher::Literal('\n'), false),
                        't' => (CharMatcher::Literal('\t'), false),
                        'r' => (CharMatcher::Literal('\r'), false),
                        other => (CharMatcher::Literal(other), false),
                    }
                }
            }
            '[' => {
                if let Some((class_matcher, next_i)) = parse_char_class(&chars, i) {
                    i = next_i;
                    (class_matcher, true)
                } else {
                    i += 1;
                    (CharMatcher::Literal('['), false)
                }
            }
            '*' => {
                i += 1;
                tokens.push(PatternToken::ZeroOrMore(CharMatcher::Any));
                continue;
            }
            '?' => {
                i += 1;
                tokens.push(PatternToken::Single(CharMatcher::Any));
                continue;
            }
            other => {
                i += 1;
                (CharMatcher::Literal(other), false)
            }
        };

        if is_quantifiable_class && i < len {
            match chars[i] {
                '*' => {
                    i += 1;
                    tokens.push(PatternToken::ZeroOrMore(matcher));
                    continue;
                }
                '+' => {
                    i += 1;
                    tokens.push(PatternToken::OneOrMore(matcher));
                    continue;
                }
                '?' => {
                    i += 1;
                    tokens.push(PatternToken::Optional(matcher));
                    continue;
                }
                _ => {}
            }
        }

        tokens.push(PatternToken::Single(matcher));
    }

    CompiledPattern {
        anchor_start,
        anchor_end,
        tokens,
    }
}

fn parse_char_class(chars: &[char], open_idx: usize) -> Option<(CharMatcher, usize)> {
    let len = chars.len();
    let mut i = open_idx + 1;
    if i >= len {
        return None;
    }

    let negated = if chars[i] == '^' || chars[i] == '!' {
        i += 1;
        true
    } else {
        false
    };

    let mut atoms = Vec::new();
    let mut first = true;
    while i < len {
        if chars[i] == ']' && !first {
            return Some((CharMatcher::Class { negated, atoms }, i + 1));
        }
        first = false;

        let atom = if chars[i] == '\\' && i + 1 < len {
            let esc = chars[i + 1];
            i += 2;
            match esc {
                'd' => ClassAtom::Digit,
                'w' => ClassAtom::Word,
                's' => ClassAtom::Space,
                'n' => ClassAtom::Single('\n'),
                't' => ClassAtom::Single('\t'),
                'r' => ClassAtom::Single('\r'),
                other => ClassAtom::Single(other),
            }
        } else {
            let ch = chars[i];
            i += 1;
            ClassAtom::Single(ch)
        };

        if let ClassAtom::Single(start_ch) = atom {
            if i + 1 < len && chars[i] == '-' && chars[i + 1] != ']' {
                i += 1; // consume '-'
                let end_ch = if chars[i] == '\\' && i + 1 < len {
                    let esc = chars[i + 1];
                    i += 2;
                    esc
                } else {
                    let ch = chars[i];
                    i += 1;
                    ch
                };
                if start_ch <= end_ch {
                    atoms.push(ClassAtom::Range(start_ch, end_ch));
                } else {
                    atoms.push(ClassAtom::Range(end_ch, start_ch));
                }
                continue;
            }
        }
        atoms.push(atom);
    }

    None
}

/// Confronta `text` con un pattern glob/wildcard esteso con classi di caratteri e ancore (pure Rust, O(N*M)).
///
/// Sintassi supportata (case-sensitive):
/// - Ancore: `^` (inizio testo), `$` (fine testo); senza ancore cerca il match in qualsiasi sottostringa.
/// - Wildcard glob: `*` (0 o più caratteri qualsiasi), `?` (1 carattere qualsiasi).
/// - Classi di caratteri: `[abc]`, `[a-z]`, `[^0-9]` / `[!0-9]`, e abbreviazioni `\d`, `\D`, `\w`, `\W`, `\s`, `\S`.
/// - Quantificatori subito dopo una classe o abbreviazione: `*` (0+), `+` (1+), `?` (0 o 1), es. `[-+]?\d+\.\d+`.
/// - Escape con `\`: `\*`, `\?`, `\[`, `\]`, `\^`, `\$`, `\\`, `\.`, `\+`, `\n`, `\t`.
pub fn matches_pattern(text: &str, pattern: &str) -> bool {
    let compiled = compile_pattern(pattern);
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();

    let mut dp = vec![false; n + 1];
    if compiled.anchor_start {
        dp[0] = true;
    } else {
        dp.fill(true);
    }

    for token in &compiled.tokens {
        let mut next = vec![false; n + 1];
        match token {
            PatternToken::Single(m) => {
                for i in 0..n {
                    if dp[i] && m.matches(chars[i]) {
                        next[i + 1] = true;
                    }
                }
            }
            PatternToken::Optional(m) => {
                for i in 0..=n {
                    if dp[i] {
                        next[i] = true;
                        if i < n && m.matches(chars[i]) {
                            next[i + 1] = true;
                        }
                    }
                }
            }
            PatternToken::ZeroOrMore(m) => {
                for i in 0..=n {
                    if dp[i] {
                        next[i] = true;
                    }
                    if next[i] && i < n && m.matches(chars[i]) {
                        next[i + 1] = true;
                    }
                }
            }
            PatternToken::OneOrMore(m) => {
                for i in 0..n {
                    if (dp[i] || next[i]) && m.matches(chars[i]) {
                        next[i + 1] = true;
                    }
                }
            }
        }
        dp = next;
    }

    if compiled.anchor_end {
        dp[n]
    } else {
        dp.into_iter().any(|b| b)
    }
}

/// Esporta i risultati di una classe intera in CSV (pronto per Excel / Registro Elettronico).
#[allow(dead_code)]
pub fn class_report_to_csv(rows: &[StudentGradeRow]) -> String {
    let csv_cell = |s: &str| -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains(';') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    let mut out = String::from("File,Superati,Totali,Percentuale,Esito,Dettagli\n");
    for r in rows {
        let pct = (r.passed * 100).checked_div(r.total).unwrap_or(0);
        let status = if r.error.is_some() {
            "ERRORE"
        } else if r.passed == r.total && r.total > 0 {
            "SUPERATO"
        } else {
            "INCOMPLETO"
        };
        let details = r.error.as_deref().unwrap_or("");
        out.push_str(&format!(
            "{},{},{},{}%,{},{}\n",
            csv_cell(&r.file),
            r.passed,
            r.total,
            pct,
            status,
            csv_cell(details)
        ));
    }
    out
}

/// Esporta i risultati ponderati della classe in CSV includendo punti ottenuti e massimi.
#[allow(dead_code)]
pub fn weighted_class_report_to_csv(rows: &[WeightedStudentGradeRow]) -> String {
    let csv_cell = |s: &str| -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains(';') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    let mut out = String::from(
        "File,Superati,Totali,PuntiOttenuti,PuntiMassimi,Percentuale,Esito,Dettagli\n",
    );
    for r in rows {
        let pct = r.score_percent();
        let status = if r.error.is_some() {
            "ERRORE"
        } else if r.passed == r.total && r.total > 0 {
            "SUPERATO"
        } else {
            "INCOMPLETO"
        };
        let details = r.error.as_deref().unwrap_or("");
        out.push_str(&format!(
            "{},{},{},{},{},{:.1}%,{},{}\n",
            csv_cell(&r.file),
            r.passed,
            r.total,
            format_points(r.earned_points),
            format_points(r.max_points),
            pct,
            status,
            csv_cell(details)
        ));
    }
    out
}

/// Genera un report HTML standalone, pulito e stampabile per l'intera classe.
#[allow(dead_code)]
pub fn export_class_html_report(suite: &TestSuite, rows: &[StudentGradeRow]) -> String {
    let weighted_rows: Vec<WeightedStudentGradeRow> =
        rows.iter().map(WeightedStudentGradeRow::from_row).collect();
    render_class_html_report(suite, &weighted_rows, false)
}

/// Genera un report HTML standalone, pulito e stampabile con punteggi ponderati per studente.
#[allow(dead_code)]
pub fn export_weighted_class_html_report(
    suite: &TestSuite,
    rows: &[WeightedStudentGradeRow],
) -> String {
    render_class_html_report(suite, rows, true)
}

#[allow(dead_code)]
fn render_class_html_report(
    suite: &TestSuite,
    rows: &[WeightedStudentGradeRow],
    show_points_column: bool,
) -> String {
    let total_students = rows.len();
    let passed_students = rows
        .iter()
        .filter(|r| r.error.is_none() && r.passed == r.total && r.total > 0)
        .count();
    let error_students = rows.iter().filter(|r| r.error.is_some()).count();

    let scores: Vec<f64> = rows
        .iter()
        .map(WeightedStudentGradeRow::score_percent)
        .collect();
    let avg_pct = if scores.is_empty() {
        0.0
    } else {
        scores.iter().sum::<f64>() / scores.len() as f64
    };
    let min_pct = scores.iter().copied().fold(f64::INFINITY, f64::min);
    let min_pct = if min_pct.is_finite() { min_pct } else { 0.0 };
    let max_pct = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let max_pct = if max_pct.is_finite() { max_pct } else { 0.0 };
    let pass_rate = if total_students > 0 {
        (passed_students as f64 / total_students as f64) * 100.0
    } else {
        0.0
    };

    let escaped_title = html_escape(&suite.title);
    let suite_max_pts = format_points(suite.max_points());
    let col_span = if show_points_column { 7 } else { 6 };

    let mut rows_html = String::new();
    if rows.is_empty() {
        rows_html.push_str(&format!(
            "<tr><td colspan=\"{col_span}\" class=\"empty\">Nessun elaborato valutato.</td></tr>\n"
        ));
    } else {
        for (idx, r) in rows.iter().enumerate() {
            let pct = r.score_percent().clamp(0.0, 100.0);
            let (badge_class, status_label) = if r.error.is_some() {
                ("badge-err", "ERRORE")
            } else if r.passed == r.total && r.total > 0 {
                ("badge-ok", "SUPERATO")
            } else {
                ("badge-warn", "INCOMPLETO")
            };
            let details_text = if let Some(err) = &r.error {
                html_escape(err)
            } else if !r.results.is_empty() {
                let failed: Vec<String> = r
                    .results
                    .iter()
                    .filter(|c| !c.passed)
                    .map(|c| format!("{}: {}", html_escape(&c.name), html_escape(&c.reason)))
                    .collect();
                if failed.is_empty() {
                    "Tutti i test superati".into()
                } else {
                    failed.join("<br>")
                }
            } else if r.passed == r.total && r.total > 0 {
                "Tutti i test superati".into()
            } else {
                format!("{} test non superati", r.total.saturating_sub(r.passed))
            };
            let points_cell = if show_points_column {
                format!(
                    "<td class=\"num\">{} / {}</td>",
                    format_points(r.earned_points),
                    format_points(r.max_points)
                )
            } else {
                String::new()
            };
            rows_html.push_str(&format!(
                "<tr>\
                 <td class=\"num\">{}</td>\
                 <td class=\"mono\">{}</td>\
                 <td class=\"num\">{} / {}</td>\
                 {}\
                 <td><div class=\"bar-wrap\"><div class=\"bar-fill {}\" style=\"width:{:.1}%\"></div></div> <span class=\"pct\">{:.1}%</span></td>\
                 <td><span class=\"badge {}\">{}</span></td>\
                 <td class=\"details\">{}</td>\
                 </tr>\n",
                idx + 1,
                html_escape(&r.file),
                r.passed,
                r.total,
                points_cell,
                badge_class,
                pct,
                pct,
                badge_class,
                status_label,
                details_text
            ));
        }
    }

    let mut cases_html = String::new();
    for (idx, c) in suite.cases.iter().enumerate() {
        let opts = suite.case_options(idx);
        let mut criteria = Vec::new();
        if !c.expected_contains.is_empty() {
            criteria.push(format!(
                "contiene: {}",
                html_escape(&c.expected_contains.join(", "))
            ));
        }
        if let Some(last) = &c.expected_last_line {
            criteria.push(format!("ultima riga: {}", html_escape(last)));
        }
        if opts.expected_exact.is_some() {
            criteria.push("match esatto multilinea".into());
        }
        if let Some(pat) = &opts.expected_pattern {
            criteria.push(format!("pattern: <code>{}</code>", html_escape(pat)));
        }
        if let Some(tol) = opts.effective_tolerance() {
            criteria.push(format!("tolleranza: &plusmn;{tol}"));
        }
        cases_html.push_str(&format!(
            "<tr><td class=\"num\">{}</td><td>{}</td><td class=\"num\">{}</td><td class=\"details\">{}</td></tr>\n",
            idx + 1,
            html_escape(&c.name),
            format_points(opts.effective_weight()),
            criteria.join(" &middot; ")
        ));
    }

    let points_th = if show_points_column {
        "<th class=\"num\">Punti</th>"
    } else {
        ""
    };

    format!(
        "<!DOCTYPE html>\n\
<html lang=\"it\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>Report Classe — {escaped_title}</title>\n\
<style>\n\
  :root {{ --bg:#f8fafc; --card:#ffffff; --ink:#0f172a; --muted:#475569; --border:#e2e8f0; --ok:#15803d; --ok-bg:#dcfce7; --warn:#b45309; --warn-bg:#fef3c7; --err:#b91c1c; --err-bg:#fee2e2; --accent:#2563eb; }}\n\
  * {{ box-sizing:border-box; }}\n\
  body {{ margin:0; padding:28px; font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif; background:var(--bg); color:var(--ink); line-height:1.45; }}\n\
  .wrap {{ max-width:1040px; margin:0 auto; }}\n\
  header {{ background:var(--card); border:1px solid var(--border); border-radius:12px; padding:20px 24px; margin-bottom:20px; }}\n\
  h1 {{ margin:0 0 6px; font-size:1.5rem; }}\n\
  .meta {{ color:var(--muted); font-size:0.92rem; }}\n\
  .stats {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(180px,1fr)); gap:12px; margin-bottom:20px; }}\n\
  .stat {{ background:var(--card); border:1px solid var(--border); border-radius:10px; padding:14px 16px; }}\n\
  .stat .label {{ font-size:0.78rem; text-transform:uppercase; letter-spacing:0.04em; color:var(--muted); }}\n\
  .stat .value {{ font-size:1.45rem; font-weight:700; margin-top:4px; }}\n\
  .stat .sub {{ font-size:0.82rem; color:var(--muted); margin-top:2px; }}\n\
  section {{ background:var(--card); border:1px solid var(--border); border-radius:12px; padding:18px 20px; margin-bottom:20px; }}\n\
  h2 {{ margin:0 0 12px; font-size:1.1rem; }}\n\
  table {{ width:100%; border-collapse:collapse; font-size:0.92rem; }}\n\
  th, td {{ padding:9px 10px; border-bottom:1px solid var(--border); text-align:left; vertical-align:middle; }}\n\
  th {{ font-size:0.8rem; text-transform:uppercase; letter-spacing:0.03em; color:var(--muted); background:#f1f5f9; }}\n\
  tr:last-child td {{ border-bottom:none; }}\n\
  .num {{ text-align:right; font-variant-numeric:tabular-nums; white-space:nowrap; }}\n\
  .mono {{ font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace; font-size:0.88rem; }}\n\
  .details {{ font-size:0.84rem; color:var(--muted); }}\n\
  .empty {{ text-align:center; padding:24px; color:var(--muted); }}\n\
  .bar-wrap {{ display:inline-block; width:88px; height:8px; background:#e2e8f0; border-radius:999px; overflow:hidden; vertical-align:middle; margin-right:6px; }}\n\
  .bar-fill {{ height:100%; border-radius:999px; }}\n\
  .bar-fill.badge-ok {{ background:var(--ok); }}\n\
  .bar-fill.badge-warn {{ background:var(--warn); }}\n\
  .bar-fill.badge-err {{ background:var(--err); }}\n\
  .pct {{ font-weight:600; font-variant-numeric:tabular-nums; }}\n\
  .badge {{ display:inline-block; padding:2px 9px; border-radius:999px; font-size:0.75rem; font-weight:700; letter-spacing:0.03em; }}\n\
  .badge-ok {{ background:var(--ok-bg); color:var(--ok); }}\n\
  .badge-warn {{ background:var(--warn-bg); color:var(--warn); }}\n\
  .badge-err {{ background:var(--err-bg); color:var(--err); }}\n\
  footer {{ text-align:center; font-size:0.8rem; color:var(--muted); margin-top:8px; }}\n\
  @media print {{\n\
    body {{ background:#ffffff; padding:0; }}\n\
    header, .stat, section {{ border:1px solid #cbd5e1; break-inside:avoid; }}\n\
    th {{ background:#f1f5f9 !important; -webkit-print-color-adjust:exact; print-color-adjust:exact; }}\n\
    .badge, .bar-fill {{ -webkit-print-color-adjust:exact; print-color-adjust:exact; }}\n\
  }}\n\
</style>\n\
</head>\n\
<body>\n\
<div class=\"wrap\">\n\
  <header>\n\
    <h1>Report Auto-Grader: {escaped_title}</h1>\n\
    <div class=\"meta\">Casi di test: <strong>{}</strong> &middot; Punteggio massimo suite: <strong>{}</strong> pt &middot; Studenti valutati: <strong>{}</strong></div>\n\
  </header>\n\
  <div class=\"stats\">\n\
    <div class=\"stat\"><div class=\"label\">Media classe</div><div class=\"value\">{:.1}%</div><div class=\"sub\">Su {} elaborati</div></div>\n\
    <div class=\"stat\"><div class=\"label\">Tasso superamento</div><div class=\"value\">{:.1}%</div><div class=\"sub\">{} / {} superati ({} errori)</div></div>\n\
    <div class=\"stat\"><div class=\"label\">Minimo</div><div class=\"value\">{:.1}%</div><div class=\"sub\">Punteggio più basso</div></div>\n\
    <div class=\"stat\"><div class=\"label\">Massimo</div><div class=\"value\">{:.1}%</div><div class=\"sub\">Punteggio più alto</div></div>\n\
  </div>\n\
  <section>\n\
    <h2>Dettaglio per studente</h2>\n\
    <table>\n\
      <thead><tr><th class=\"num\">#</th><th>Elaborato</th><th class=\"num\">Test</th>{points_th}<th>Punteggio</th><th>Esito</th><th>Dettagli</th></tr></thead>\n\
      <tbody>\n\
{rows_html}      </tbody>\n\
    </table>\n\
  </section>\n\
  <section>\n\
    <h2>Criteri della suite</h2>\n\
    <table>\n\
      <thead><tr><th class=\"num\">#</th><th>Caso di test</th><th class=\"num\">Peso</th><th>Verifiche</th></tr></thead>\n\
      <tbody>\n\
{cases_html}      </tbody>\n\
    </table>\n\
  </section>\n\
  <footer>Generato da FlowgoCraft Auto-Grader v2</footer>\n\
</div>\n\
</body>\n\
</html>\n",
        suite.cases.len(),
        suite_max_pts,
        total_students,
        avg_pct,
        total_students,
        pass_rate,
        passed_students,
        total_students,
        error_students,
        min_pct,
        max_pct,
    )
}

#[allow(dead_code)]
fn format_points(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let rounded = (v * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round() as i64)
    } else {
        let s = format!("{rounded:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[allow(dead_code)]
fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Function, Statement, StmtKind, VarType};

    fn make_main_program(body: Vec<Statement>) -> Program {
        let mut func = Function::main_empty();
        func.body = body;
        let mut prog = Program::new();
        prog.functions = vec![func];
        prog
    }

    #[test]
    fn grades_sum_loop_pass_and_fail_cases() {
        let prog = Program::example_sum_loop();
        let suite = TestSuite::from_json(
            r#"{
                "title": "Test Somma N",
                "cases": [
                    { "name": "n=5", "inputs": ["5"], "expected_contains": ["15"] },
                    { "name": "n=10", "inputs": ["10"], "expected_contains": ["55"] },
                    { "name": "sbagliato apposta", "inputs": ["3"], "expected_contains": ["999"] }
                ]
            }"#,
        )
        .unwrap();
        let report = run_test_suite(&prog, &suite);
        assert_eq!(report.total, 3);
        assert_eq!(report.passed, 2);
        assert!((report.earned_points - 2.0).abs() < 1e-9);
        assert!((report.max_points - 3.0).abs() < 1e-9);
        assert!((report.score_percent() - (200.0 / 3.0)).abs() < 1e-6);
        assert!(report.results[0].passed);
        assert!(report.results[1].passed);
        assert!(!report.results[2].passed);

        let csv = class_report_to_csv(&[StudentGradeRow {
            file: "rossi.fprg".into(),
            passed: report.passed,
            total: report.total,
            error: None,
        }]);
        assert!(csv.contains("rossi.fprg,2,3,66%,INCOMPLETO"));
    }

    #[test]
    fn weighted_scoring_and_json_round_trip() {
        let empty = TestSuite::empty();
        assert_eq!(empty.cases.len(), 1);
        assert_eq!(empty.case_options.len(), 1);
        assert!((empty.max_points() - 1.0).abs() < 1e-9);

        let prog = Program::example_sum_loop();
        let mut suite = TestSuite::from_json(
            r#"{
                "title": "Verifica Ponderata",
                "cases": [
                    { "name": "base", "inputs": ["1"], "expected_contains": ["1"], "weight": 1.0 },
                    { "name": "sbagliato", "inputs": ["5"], "expected_contains": ["999"], "weight": 2.0 },
                    { "name": "avanzato", "inputs": ["10"], "expected_contains": ["55"], "weight": 5.0, "expected_pattern": "*55$" }
                ]
            }"#,
        )
        .unwrap();

        let report = run_test_suite(&prog, &suite);
        assert_eq!(report.passed, 2);
        assert_eq!(report.total, 3);
        assert!((report.max_points - 8.0).abs() < 1e-9);
        assert!((report.earned_points - 6.0).abs() < 1e-9);
        assert!((report.score_percent() - 75.0).abs() < 1e-9);
        assert!((report.results[0].earned_points - 1.0).abs() < 1e-9);
        assert!((report.results[1].earned_points - 0.0).abs() < 1e-9);
        assert!((report.results[2].earned_points - 5.0).abs() < 1e-9);
        assert!((report.results[2].score_percent() - 100.0).abs() < 1e-9);

        // Round-trip through JSON
        suite.case_options_mut(0).numeric_tolerance = Some(0.01);
        suite.add_case_with_options(
            TestCase {
                name: "extra".into(),
                inputs: vec!["2".into()],
                expected_contains: vec!["3".into()],
                expected_last_line: None,
            },
            TestCaseOptions {
                weight: 2.5,
                numeric_tolerance: Some(0.05),
                expected_exact: None,
                expected_pattern: Some("*3$".into()),
            },
        );
        let serialized = suite.to_json_pretty();
        let mut reparsed = TestSuite::from_json(&serialized).unwrap();
        assert_eq!(reparsed.cases.len(), 4);
        assert_eq!(reparsed.case_options(0).numeric_tolerance, Some(0.01));
        assert!((reparsed.case_options(2).weight - 5.0).abs() < 1e-9);
        assert!((reparsed.case_options(3).weight - 2.5).abs() < 1e-9);
        assert_eq!(
            reparsed.case_options(3).expected_pattern.as_deref(),
            Some("*3$")
        );
        let removed = reparsed.remove_case(1).unwrap();
        assert_eq!(removed.0.name, "sbagliato");
        assert!((removed.1.weight - 2.0).abs() < 1e-9);
        assert_eq!(reparsed.cases.len(), 3);
        assert!((reparsed.case_options(1).weight - 5.0).abs() < 1e-9);

        // Invalid weights and tolerances are rejected
        assert!(TestSuite::from_json(
            r#"{"title":"Bad","cases":[{"name":"z","inputs":[],"expected_contains":[],"weight":0}]}"#
        )
        .is_err());
        assert!(TestSuite::from_json(
            r#"{"title":"Bad","cases":[{"name":"neg","inputs":[],"expected_contains":[],"weight":-2.0}]}"#
        )
        .is_err());
        assert!(TestSuite::from_json(
            r#"{"title":"Bad","cases":[{"name":"tol","inputs":[],"expected_contains":[],"numeric_tolerance":-0.1}]}"#
        )
        .is_err());
    }

    #[test]
    fn real_numeric_tolerance_pass_and_fail() {
        // Program: reads Real r, prints labeled area and pure Real result on last line.
        let prog = make_main_program(vec![
            Statement::new(
                1,
                StmtKind::Declare {
                    names: vec!["r".into(), "area".into()],
                    var_type: VarType::Real,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                2,
                StmtKind::Input {
                    variable: "r".into(),
                },
            ),
            Statement::new(
                3,
                StmtKind::Assign {
                    variable: "area".into(),
                    expression: "r * r * 3.14159265".into(),
                },
            ),
            Statement::new(
                4,
                StmtKind::Output {
                    expression: "\"Area = \" & area".into(),
                    newline: true,
                },
            ),
            Statement::new(
                5,
                StmtKind::Output {
                    expression: "area".into(),
                    newline: true,
                },
            ),
        ]);

        let suite = TestSuite::from_json(
            r#"{
                "title": "Real Tolerance",
                "cases": [
                    {
                        "name": "r=1 within tol",
                        "inputs": ["1"],
                        "expected_contains": ["3.1416"],
                        "expected_last_line": "3.1416",
                        "numeric_tolerance": 0.001
                    },
                    {
                        "name": "r=5 labeled tolerance",
                        "inputs": ["5"],
                        "expected_contains": ["Area", "78.54"],
                        "expected_last_line": "78.54",
                        "numeric_tolerance": 0.005
                    },
                    {
                        "name": "r=1 outside tol",
                        "inputs": ["1"],
                        "expected_contains": ["3.15"],
                        "numeric_tolerance": 0.001
                    },
                    {
                        "name": "r=1 last line outside tol",
                        "inputs": ["1"],
                        "expected_contains": [],
                        "expected_last_line": "3.20",
                        "numeric_tolerance": 0.01
                    }
                ]
            }"#,
        )
        .unwrap();

        let report = run_test_suite(&prog, &suite);
        assert_eq!(report.total, 4);
        assert_eq!(report.passed, 2);
        assert!(report.results[0].passed, "{}", report.results[0].reason);
        assert!(report.results[1].passed, "{}", report.results[1].reason);
        assert!(!report.results[2].passed);
        assert!(report.results[2].reason.contains("3.15"));
        assert!(!report.results[3].passed);
        assert!(report.results[3].reason.contains("3.20"));

        // Scientific notation & negative tokens
        assert!(lines_match_with_tolerance(
            "Risultato: -2.5002",
            "-2.5",
            0.001,
            true
        ));
        assert!(lines_match_with_tolerance(
            "Val = 1.5e-3",
            "Val = 0.0015001",
            1e-6,
            true
        ));
        assert!(!lines_match_with_tolerance(
            "Val = 1.5e-3",
            "Val = 0.002",
            1e-6,
            true
        ));
    }

    #[test]
    fn exact_multiline_match_and_mismatch() {
        let prog = make_main_program(vec![
            Statement::new(
                1,
                StmtKind::Output {
                    expression: "\"Riga 1\"".into(),
                    newline: true,
                },
            ),
            Statement::new(
                2,
                StmtKind::Output {
                    expression: "\"Riga 2: 3.14159\"".into(),
                    newline: true,
                },
            ),
            Statement::new(
                3,
                StmtKind::Output {
                    expression: "\"Fine\"".into(),
                    newline: true,
                },
            ),
        ]);

        let suite = TestSuite::from_json(
            r#"{
                "title": "Exact Multiline",
                "cases": [
                    {
                        "name": "normalized CRLF and spaces pass",
                        "inputs": [],
                        "expected_contains": [],
                        "expected_exact": "  Riga 1  \r\n  Riga 2: 3.14159 \r\n Fine \r\n"
                    },
                    {
                        "name": "case mismatch fails",
                        "inputs": [],
                        "expected_contains": [],
                        "expected_exact": "riga 1\nRiga 2: 3.14159\nFine"
                    },
                    {
                        "name": "missing line fails",
                        "inputs": [],
                        "expected_contains": [],
                        "expected_exact": "Riga 1\nRiga 2: 3.14159"
                    },
                    {
                        "name": "exact with numeric tolerance passes",
                        "inputs": [],
                        "expected_contains": [],
                        "expected_exact": "Riga 1\nRiga 2: 3.1416\nFine",
                        "numeric_tolerance": 0.001
                    }
                ]
            }"#,
        )
        .unwrap();

        let report = run_test_suite(&prog, &suite);
        assert_eq!(report.total, 4);
        assert_eq!(report.passed, 2);
        assert!(report.results[0].passed, "{}", report.results[0].reason);
        assert!(!report.results[1].passed);
        assert!(!report.results[2].passed);
        assert!(report.results[3].passed, "{}", report.results[3].reason);
    }

    #[test]
    fn pattern_matching_globs_classes_anchors_and_suite() {
        // Globs and literal dot
        assert!(matches_pattern("Area: 3.14159", "Area: 3.*"));
        assert!(!matches_pattern("Area: 300", "Area: 3.*"));
        assert!(matches_pattern("test_07.fprg", "^test_??.fprg$"));
        assert!(!matches_pattern("test_7.fprg", "^test_??.fprg$"));

        // Character classes, ranges, negation, shorthands, quantifiers
        assert!(matches_pattern(
            "Valore: -42.75",
            r"^Valore:\s+[-+]?\d+\.\d+$"
        ));
        assert!(matches_pattern(
            "Valore: +0.5",
            r"^Valore:\s+[-+]?\d+\.\d+$"
        ));
        assert!(!matches_pattern(
            "Valore: abc",
            r"^Valore:\s+[-+]?\d+\.\d+$"
        ));
        assert!(matches_pattern("Ciao", "^[A-Z][a-z]+$"));
        assert!(!matches_pattern("ciao", "^[A-Z][a-z]+$"));
        assert!(matches_pattern("abc", "^[^0-9]+$"));
        assert!(!matches_pattern("ab3c", "^[^0-9]+$"));
        assert!(matches_pattern("xyz", "^[!0-9]+$"));
        assert!(!matches_pattern("x9z", "^[!0-9]+$"));

        // Anchors vs unanchored + escapes
        assert!(matches_pattern("foo 123 bar", r"\d+"));
        assert!(!matches_pattern("foo 123 bar", r"^\d+$"));
        assert!(matches_pattern("123", r"^\d+$"));
        assert!(matches_pattern("", "^$"));
        assert!(!matches_pattern("a", "^$"));
        assert!(matches_pattern("^100$", r"^\^100\$$"));
        assert!(matches_pattern("1 + 4 + 9 = 14", "1 + 4 + 9 = 14"));

        // Pathological wildcard must stay O(N*M)
        let long = "a".repeat(200);
        assert!(!matches_pattern(&long, "*a*a*a*a*a*a*a*a*b"));

        // End-to-end with Program
        let prog = Program::example_sum_loop();
        let suite = TestSuite::from_json(
            r#"{
                "title": "Pattern Suite",
                "cases": [
                    {
                        "name": "matches anchored pattern",
                        "inputs": ["5"],
                        "expected_contains": [],
                        "expected_pattern": "^Quanti*La somma da 1 a [0-9]+ è 15$"
                    },
                    {
                        "name": "fails non-matching pattern",
                        "inputs": ["5"],
                        "expected_contains": [],
                        "expected_pattern": "^Solo numero: \\d+$"
                    }
                ]
            }"#,
        )
        .unwrap();
        let report = run_test_suite(&prog, &suite);
        assert_eq!(report.passed, 1);
        assert!(report.results[0].passed, "{}", report.results[0].reason);
        assert!(!report.results[1].passed);
        assert!(report.results[1].reason.contains("pattern"));
    }

    #[test]
    fn handles_infinite_loop_and_missing_or_invalid_input() {
        // Infinite loop program
        let inf_prog = make_main_program(vec![
            Statement::new(
                1,
                StmtKind::Declare {
                    names: vec!["x".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                2,
                StmtKind::Assign {
                    variable: "x".into(),
                    expression: "0".into(),
                },
            ),
            Statement::new(
                3,
                StmtKind::While {
                    condition: "true".into(),
                    body: vec![Statement::new(
                        4,
                        StmtKind::Assign {
                            variable: "x".into(),
                            expression: "x + 1".into(),
                        },
                    )],
                },
            ),
        ]);
        let inf_suite = TestSuite::from_json(
            r#"{
                "title": "Loop guard",
                "cases": [{ "name": "inf", "inputs": [], "expected_contains": ["0"], "weight": 3.0 }]
            }"#,
        )
        .unwrap();
        let inf_report = run_test_suite(&inf_prog, &inf_suite);
        assert_eq!(inf_report.passed, 0);
        assert!((inf_report.earned_points - 0.0).abs() < 1e-9);
        assert!((inf_report.max_points - 3.0).abs() < 1e-9);
        assert!(inf_report.results[0].reason.contains("50000"));
        assert!(inf_report.results[0].reason.contains("ciclo infinito"));

        // Missing & invalid input
        let input_prog = make_main_program(vec![
            Statement::new(
                1,
                StmtKind::Declare {
                    names: vec!["a".into(), "b".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                2,
                StmtKind::Input {
                    variable: "a".into(),
                },
            ),
            Statement::new(
                3,
                StmtKind::Input {
                    variable: "b".into(),
                },
            ),
            Statement::new(
                4,
                StmtKind::Output {
                    expression: "a + b".into(),
                    newline: true,
                },
            ),
        ]);
        let in_suite = TestSuite::from_json(
            r#"{
                "title": "Input checks",
                "cases": [
                    { "name": "missing second input", "inputs": ["10"], "expected_contains": ["10"] },
                    { "name": "invalid integer input", "inputs": ["abc", "2"], "expected_contains": ["2"] }
                ]
            }"#,
        )
        .unwrap();
        let in_report = run_test_suite(&input_prog, &in_suite);
        assert_eq!(in_report.passed, 0);
        assert!(in_report.results[0].reason.contains("Input mancante"));
        assert!(in_report.results[1].reason.contains("rifiutato"));
    }

    #[test]
    fn exports_standalone_html_class_report_with_stats_and_escaping() {
        let suite = TestSuite::from_json(
            r#"{
                "title": "Verifica <Informatica> & Algoritmi",
                "cases": [
                    { "name": "Caso 1", "inputs": ["5"], "expected_contains": ["15"], "weight": 2.0 },
                    { "name": "Caso 2", "inputs": ["10"], "expected_contains": ["55"], "weight": 3.0 }
                ]
            }"#,
        )
        .unwrap();
        let rows = vec![
            StudentGradeRow {
                file: "bianchi.fprg".into(),
                passed: 2,
                total: 2,
                error: None,
            },
            StudentGradeRow {
                file: "rossi.fprg".into(),
                passed: 1,
                total: 2,
                error: None,
            },
            StudentGradeRow {
                file: "<script>alert(1)</script>.fprg".into(),
                passed: 0,
                total: 2,
                error: Some("XML <non valido> & troncato".into()),
            },
        ];

        assert!((rows[0].score_percent() - 100.0).abs() < 1e-9);
        assert!((rows[1].score_percent() - 50.0).abs() < 1e-9);
        assert!((rows[2].score_percent() - 0.0).abs() < 1e-9);

        let html = export_class_html_report(&suite, &rows);
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("@media print"));
        assert!(html.contains("Verifica &lt;Informatica&gt; &amp; Algoritmi"));
        // Average = (100 + 50 + 0) / 3 = 50.0%, pass rate = 1/3 = 33.3%, min = 0.0%, max = 100.0%
        assert!(html.contains("50.0%"));
        assert!(html.contains("33.3%"));
        assert!(html.contains("0.0%"));
        assert!(html.contains("100.0%"));
        assert!(html.contains("bianchi.fprg"));
        assert!(html.contains("SUPERATO"));
        assert!(html.contains("INCOMPLETO"));
        assert!(html.contains("ERRORE"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;.fprg"));
        assert!(!html.contains("<script>alert(1)</script>"));
        assert!(html.contains("XML &lt;non valido&gt; &amp; troncato"));

        // Empty class produces clean HTML without NaN/inf
        let empty_html = export_class_html_report(&suite, &[]);
        assert!(empty_html.contains("Nessun elaborato valutato."));
        assert!(!empty_html.contains("NaN"));
        assert!(!empty_html.contains("inf"));

        // Weighted HTML & CSV report
        let prog = Program::example_sum_loop();
        let rep = run_test_suite(&prog, &suite);
        let wrows = vec![
            WeightedStudentGradeRow::from_report("verdi.fprg", &rep),
            WeightedStudentGradeRow::from_error("neri.fprg", &suite, "Errore parse"),
        ];
        let whtml = export_weighted_class_html_report(&suite, &wrows);
        assert!(whtml.contains("5 / 5"));
        assert!(whtml.contains("verdi.fprg"));
        let wcsv = weighted_class_report_to_csv(&wrows);
        assert!(wcsv.contains("verdi.fprg,2,2,5,5,100.0%,SUPERATO"));
        assert!(wcsv.contains("neri.fprg,0,2,0,5,0.0%,ERRORE,Errore parse"));
    }

    #[test]
    fn bundled_example_suites_pass_and_legacy_json_is_compatible() {
        let sum_fprg = include_str!("../examples/01_somma_n.fprg");
        let sum_json = include_str!("../examples/01_somma_n.fctest.json");
        let sum_prog = Program::from_fprg_xml(sum_fprg).unwrap();
        let sum_suite = TestSuite::from_json(sum_json).unwrap();
        let sum_report = run_test_suite(&sum_prog, &sum_suite);
        assert_eq!(sum_report.passed, sum_report.total);
        assert!((sum_report.score_percent() - 100.0).abs() < 1e-9);

        let mat_fprg = include_str!("../examples/02_matrice_diagonale.fprg");
        let mat_json = include_str!("../examples/02_matrice_diagonale.fctest.json");
        let mat_prog = Program::from_fprg_xml(mat_fprg).unwrap();
        let mat_suite = TestSuite::from_json(mat_json).unwrap();
        let mat_report = run_test_suite(&mat_prog, &mat_suite);
        assert_eq!(mat_report.passed, mat_report.total);
        assert!((mat_report.score_percent() - 100.0).abs() < 1e-9);
    }
}
