//! Local arithmetic only: no scripting, network access, or implicit evaluation.
use rust_decimal::Decimal;

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub value: Decimal,
    pub approximate: bool,
}
impl Answer {
    pub fn full(&self) -> String {
        self.value.normalize().to_string()
    }
    pub fn display(&self) -> String {
        let full = self.full();
        let rounded = self
            .value
            .round_sf_with_strategy(12, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
            .unwrap_or(self.value);
        // Keep tiny nonzero values readable rather than displaying a misleading zero.
        let value = if rounded.is_zero() && !self.value.is_zero() {
            full.clone()
        } else {
            rounded.normalize().to_string()
        };
        if self.approximate || value != full {
            format!("≈ {value}")
        } else {
            value
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CalcError {
    pub message: String,
    pub position: usize,
    pub incomplete: bool,
}

pub fn expression_query(query: &str) -> Option<&str> {
    query.strip_prefix('=').or_else(|| query.strip_prefix('＝'))
}

pub fn evaluate(input: &str) -> Result<Answer, CalcError> {
    let mut p = Parser::new(input);
    if p.chars.len() > 4096 {
        return Err(p.error("算式最多 4096 个字符", false));
    }
    if p.chars.iter().any(|c| matches!(c, '\n' | '\r')) {
        return Err(p.error("每次输入一个算式", false));
    }
    let value = p.sum()?;
    p.space();
    if p.at != p.chars.len() {
        let message = match p.chars[p.at] {
            '(' => "括号前请加乘号".into(),
            ',' => "千分位分隔符只能用于数字的整数部分".into(),
            ')' => "多了一个右括号".into(),
            '=' | '＝' => "不支持比较运算".into(),
            c => format!("不支持“{c}”，请检查算式"),
        };
        return Err(p.error(&message, false));
    }
    Ok(Answer {
        value,
        approximate: p.approximate,
    })
}

/// Recognize a single signed number using the same rules as expression literals.
pub fn is_number(input: &str) -> bool {
    let mut p = Parser::new(input.trim());
    if p.chars.is_empty() || p.chars.len() > 4096 {
        return false;
    }
    if matches!(p.chars.first(), Some('+' | '-')) {
        p.at += 1;
    }
    p.number().is_ok() && p.at == p.chars.len()
}

struct Parser {
    chars: Vec<char>,
    at: usize,
    depth: usize,
    approximate: bool,
}
impl Parser {
    fn new(input: &str) -> Self {
        let chars = input
            .chars()
            .map(|c| match c {
                '０'..='９' => char::from_u32(c as u32 - '０' as u32 + '0' as u32).unwrap(),
                '＋' => '+',
                '−' | '－' => '-',
                '×' | '＊' => '*',
                '÷' | '／' => '/',
                '（' => '(',
                '）' => ')',
                '％' => '%',
                '．' => '.',
                '，' => ',',
                other => other,
            })
            .collect();
        Self {
            chars,
            at: 0,
            depth: 0,
            approximate: false,
        }
    }
    fn error(&self, message: &str, incomplete: bool) -> CalcError {
        CalcError {
            message: message.into(),
            position: self.at,
            incomplete,
        }
    }
    fn space(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }
    fn take(&mut self, c: char) -> bool {
        self.space();
        if self.chars.get(self.at) == Some(&c) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn sum(&mut self) -> Result<Decimal, CalcError> {
        let mut v = self.product()?;
        loop {
            if self.take('+') {
                let r = self.product()?;
                let n = self.checked(v.checked_add(r))?;
                if n.checked_sub(v) != Some(r) || n.checked_sub(r) != Some(v) {
                    self.approximate = true;
                }
                v = n;
            } else if self.take('-') {
                let r = self.product()?;
                let n = self.checked(v.checked_sub(r))?;
                if n.checked_add(r) != Some(v) || v.checked_sub(n) != Some(r) {
                    self.approximate = true;
                }
                v = n;
            } else {
                return Ok(v);
            }
        }
    }
    fn product(&mut self) -> Result<Decimal, CalcError> {
        let mut v = self.unary()?;
        loop {
            if self.take('*') {
                let r = self.unary()?;
                let n = self.checked(v.checked_mul(r))?;
                if !v.is_zero() && !r.is_zero() && n.is_zero() {
                    return Err(self.error("结果超出支持范围", false));
                }
                if !r.is_zero() && n.checked_div(r) != Some(v) {
                    self.approximate = true;
                }
                v = n;
            } else if self.take('/') {
                let r = self.unary()?;
                if r.is_zero() {
                    return Err(self.error("不能除以 0", false));
                }
                let n = self.checked(v.checked_div(r))?;
                if !v.is_zero() && n.is_zero() {
                    return Err(self.error("结果超出支持范围", false));
                }
                if n.checked_mul(r) != Some(v) {
                    self.approximate = true;
                }
                v = n;
            } else {
                return Ok(v);
            }
        }
    }
    fn unary(&mut self) -> Result<Decimal, CalcError> {
        // Iterative signs keep even an adversarial 4096-character input stack-safe.
        let mut negative = false;
        loop {
            if self.take('-') {
                negative = !negative;
            } else if !self.take('+') {
                break;
            }
        }
        let mut v = self.atom()?;
        if self.take('%') {
            let next = self.checked(v.checked_div(Decimal::ONE_HUNDRED))?;
            if !v.is_zero() && next.is_zero() {
                return Err(self.error("结果超出支持范围", false));
            }
            if next.checked_mul(Decimal::ONE_HUNDRED) != Some(v) {
                self.approximate = true;
            }
            v = next;
        }
        Ok(if negative { -v } else { v })
    }
    fn atom(&mut self) -> Result<Decimal, CalcError> {
        if self.take('(') {
            self.depth += 1;
            if self.depth > 64 {
                return Err(self.error("括号最多嵌套 64 层", false));
            }
            let value = self.sum()?;
            if !self.take(')') {
                return Err(self.error("还差一个右括号", self.at == self.chars.len()));
            }
            self.depth -= 1;
            return Ok(value);
        }
        self.space();
        self.number()
    }
    fn number(&mut self) -> Result<Decimal, CalcError> {
        let start = self.at;
        while self
            .chars
            .get(self.at)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
        {
            self.at += 1;
        }
        if start == self.at {
            return Err(self.error("请输入数字或括号", self.at == self.chars.len()));
        }
        let mantissa: String = self.chars[start..self.at].iter().collect();
        if mantissa.contains(',') {
            let (integer, fraction) = mantissa.split_once('.').unwrap_or((&mantissa, ""));
            let mut groups = integer.split(',');
            let first = groups.next().unwrap();
            if first.is_empty()
                || first.len() > 3
                || !first.bytes().all(|b| b.is_ascii_digit())
                || groups.any(|g| g.len() != 3 || !g.bytes().all(|b| b.is_ascii_digit()))
                || fraction.contains(',')
            {
                return Err(self.error("千分位格式有误，整数部分请按每三位分组", false));
            }
        }
        if self
            .chars
            .get(self.at)
            .is_some_and(|c| matches!(c, 'e' | 'E'))
        {
            self.at += 1;
            if self
                .chars
                .get(self.at)
                .is_some_and(|c| matches!(c, '+' | '-'))
            {
                self.at += 1;
            }
            let exponent = self.at;
            while self.chars.get(self.at).is_some_and(|c| c.is_ascii_digit()) {
                self.at += 1;
            }
            if exponent == self.at {
                return Err(self.error("请补全科学计数法指数", self.at == self.chars.len()));
            }
        }
        let token: String = self.chars[start..self.at]
            .iter()
            .filter(|c| **c != ',')
            .collect();
        let parsed = if token.contains(['e', 'E']) {
            Decimal::from_scientific(&token)
        } else {
            Decimal::from_str_exact(&token)
        };
        parsed.map_err(|_| self.error("数字格式有误或超出支持精度", token == "."))
    }
    fn checked(&self, value: Option<Decimal>) -> Result<Decimal, CalcError> {
        value.ok_or_else(|| self.error("结果超出支持范围", false))
    }
}

#[derive(Clone)]
pub struct Record {
    pub expression: String,
    pub answer: Answer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClipboardMode {
    #[default]
    Insert,
    Add,
    Subtract,
    Multiply,
    Divide,
}
impl ClipboardMode {
    pub const ALL: [Self; 5] = [
        Self::Insert,
        Self::Add,
        Self::Subtract,
        Self::Multiply,
        Self::Divide,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Insert => "插入",
            Self::Add => "+ 加",
            Self::Subtract => "− 减",
            Self::Multiply => "× 乘",
            Self::Divide => "÷ 除",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Insert => "点击插入数字",
            Self::Add => "点击数字累加",
            Self::Subtract => "点击数字连续相减",
            Self::Multiply => "点击数字累乘",
            Self::Divide => "点击数字连续相除",
        }
    }

    fn operator(self) -> Option<char> {
        match self {
            Self::Insert => None,
            Self::Add => Some('+'),
            Self::Subtract => Some('−'),
            Self::Multiply => Some('×'),
            Self::Divide => Some('÷'),
        }
    }
}

struct ClipboardStep {
    expression: String,
    confirmed: Option<Answer>,
    continuation_approximate: bool,
    show_full: bool,
}

// Only sums at the outer level need grouping before multiplying or dividing.
// This keeps repeated clicks flat and avoids exhausting the parser's nesting limit.
fn has_outer_sum(expression: &str) -> bool {
    let mut depth = 0;
    let mut previous: Option<char> = None;
    for c in Parser::new(expression).chars {
        if c.is_whitespace() {
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '+' | '-'
                if depth == 0
                    && previous.is_some_and(|p| p.is_ascii_digit() || matches!(p, ')' | '%')) =>
            {
                return true;
            }
            _ => {}
        }
        previous = Some(c);
    }
    false
}

#[derive(Default)]
pub struct Calculator {
    pub active: bool,
    pub expression: String,
    pub draft: String,
    pub confirmed: Option<Answer>,
    pub continuation_approximate: bool,
    pub history: Vec<Record>,
    pub focus: bool,
    pub show_full: bool,
    pub notice: Option<(String, std::time::Instant)>,
    pub removed: Option<(Vec<Record>, std::time::Instant)>,
    pub clipboard_mode: ClipboardMode,
    clipboard_steps: Vec<ClipboardStep>,
}
impl Calculator {
    pub fn enter(&mut self, expression: &str) {
        self.active = true;
        self.expression = expression.into();
        self.confirmed = None;
        self.continuation_approximate = false;
        self.focus = true;
        self.show_full = false;
        self.reset_clipboard_undo();
    }
    pub fn leave(&mut self) {
        self.draft = self.expression.clone();
        self.active = false;
        self.confirmed = None;
    }
    pub fn confirm(&mut self, answer: Answer) {
        if !self
            .history
            .first()
            .is_some_and(|r| r.expression == self.expression && r.answer == answer)
        {
            self.history.insert(
                0,
                Record {
                    expression: self.expression.clone(),
                    answer: answer.clone(),
                },
            );
            self.history.truncate(50);
        }
        self.confirmed = Some(answer);
        self.focus = true;
    }
    pub fn first_input(&mut self, text: &str, paste: bool) -> bool {
        let Some(answer) = self.confirmed.take() else {
            return false;
        };
        self.reset_clipboard_undo();
        let continuation = !paste && text.starts_with(['+', '-', '*', '/', '×', '÷']);
        self.continuation_approximate = continuation && answer.approximate;
        self.expression = if continuation {
            format!("({})", answer.full())
        } else {
            String::new()
        };
        true
    }

    pub fn reset_clipboard_undo(&mut self) {
        self.clipboard_steps.clear();
    }

    pub fn clear_expression(&mut self) {
        self.expression.clear();
        self.confirmed = None;
        self.continuation_approximate = false;
        self.show_full = false;
        self.focus = true;
        self.reset_clipboard_undo();
    }

    pub fn can_undo_clipboard(&self) -> bool {
        !self.clipboard_steps.is_empty()
    }

    pub fn undo_clipboard(&mut self) -> bool {
        let Some(step) = self.clipboard_steps.pop() else {
            return false;
        };
        self.expression = step.expression;
        self.confirmed = step.confirmed;
        self.continuation_approximate = step.continuation_approximate;
        self.show_full = step.show_full;
        self.focus = true;
        true
    }

    pub fn use_clipboard_number(&mut self, text: &str) -> Result<(), CalcError> {
        if !is_number(text) {
            return Err(CalcError {
                message: "这条记录不是有效数字".into(),
                position: 0,
                incomplete: false,
            });
        }
        let text = text.trim();
        let next = match self.clipboard_mode.operator() {
            None => format!("{}{text}", self.expression),
            Some(_) if self.expression.trim().is_empty() => text.to_string(),
            Some(operator) => {
                // Reject incomplete expressions and failed operations before changing any state.
                self.result()?;
                let left = self.expression.trim();
                let left = if matches!(
                    self.clipboard_mode,
                    ClipboardMode::Multiply | ClipboardMode::Divide
                ) && has_outer_sum(left)
                {
                    format!("({left})")
                } else {
                    left.to_string()
                };
                let right = if Parser::new(text)
                    .chars
                    .first()
                    .is_some_and(|c| matches!(c, '+' | '-'))
                {
                    format!("({text})")
                } else {
                    text.to_string()
                };
                format!("{left} {operator} {right}")
            }
        };
        if self.clipboard_mode != ClipboardMode::Insert {
            evaluate(&next)?;
        } else if next.chars().count() > 4096 {
            return Err(CalcError {
                message: "算式最多 4096 个字符".into(),
                position: 4096,
                incomplete: false,
            });
        }
        self.clipboard_steps.push(ClipboardStep {
            expression: self.expression.clone(),
            confirmed: self.confirmed.clone(),
            continuation_approximate: self.continuation_approximate,
            show_full: self.show_full,
        });
        // Bound undo storage independently of the calculation history.
        if self.clipboard_steps.len() > 100 {
            self.clipboard_steps.remove(0);
        }
        if self.expression.trim().is_empty() {
            self.continuation_approximate = false;
        }
        self.expression = next;
        self.confirmed = None;
        self.show_full = false;
        self.focus = true;
        Ok(())
    }

    pub fn result(&self) -> Result<Answer, CalcError> {
        evaluate(&self.expression).map(|mut answer| {
            answer.approximate |= self.continuation_approximate;
            answer
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipboard_modes_start_with_first_number_and_allow_repeated_clicks() {
        for (mode, expected) in [
            (ClipboardMode::Add, "112"),
            (ClipboardMode::Subtract, "88"),
            (ClipboardMode::Multiply, "2000"),
            (ClipboardMode::Divide, "5"),
        ] {
            let mut calc = Calculator::default();
            calc.enter("");
            calc.clipboard_mode = mode;
            calc.use_clipboard_number("100").unwrap();
            assert_eq!(calc.result().unwrap().full(), "100");
            calc.use_clipboard_number("10").unwrap();
            calc.use_clipboard_number("2").unwrap();
            assert_eq!(calc.result().unwrap().full(), expected, "{mode:?}");
        }
        let mut calc = Calculator {
            clipboard_mode: ClipboardMode::Add,
            ..Default::default()
        };
        calc.use_clipboard_number("12").unwrap();
        calc.use_clipboard_number("12").unwrap();
        assert_eq!(calc.result().unwrap().full(), "24");
        assert!(calc.undo_clipboard());
        assert_eq!(calc.expression, "12");
        assert!(calc.undo_clipboard());
        assert!(calc.expression.is_empty());
        assert!(!calc.undo_clipboard());
    }

    #[test]
    fn clipboard_mode_switches_continue_from_current_result() {
        let mut calc = Calculator::default();
        calc.enter("12 + 30");
        calc.confirm(calc.result().unwrap());
        calc.clipboard_mode = ClipboardMode::Multiply;
        calc.use_clipboard_number("5").unwrap();
        assert_eq!(calc.expression, "(12 + 30) × 5");
        assert_eq!(calc.result().unwrap().full(), "210");
        calc.clipboard_mode = ClipboardMode::Subtract;
        calc.use_clipboard_number("10").unwrap();
        assert_eq!(calc.result().unwrap().full(), "200");
        calc.clipboard_mode = ClipboardMode::Divide;
        calc.use_clipboard_number("2").unwrap();
        assert_eq!(calc.expression, "((12 + 30) × 5 − 10) ÷ 2");
        assert_eq!(calc.result().unwrap().full(), "100");
        assert!(calc.undo_clipboard());
        assert_eq!(calc.result().unwrap().full(), "200");
        assert_eq!(calc.clipboard_mode, ClipboardMode::Divide);
    }

    #[test]
    fn clipboard_handles_signed_grouped_scientific_and_full_width_numbers() {
        let mut calc = Calculator::default();
        calc.enter("0.1");
        calc.clipboard_mode = ClipboardMode::Add;
        calc.use_clipboard_number(" 0.2 ").unwrap();
        assert_eq!(calc.result().unwrap().full(), "0.3");
        calc.use_clipboard_number("8,007.00").unwrap();
        calc.clipboard_mode = ClipboardMode::Subtract;
        calc.use_clipboard_number("-2").unwrap();
        assert!(calc.expression.ends_with("− (-2)"));
        assert_eq!(calc.result().unwrap().full(), "8009.3");
        calc.clear_expression();
        calc.clipboard_mode = ClipboardMode::Multiply;
        calc.use_clipboard_number("-1e-3").unwrap();
        calc.use_clipboard_number("１，０００").unwrap();
        assert_eq!(calc.expression, "-1e-3 × １，０００");
        assert_eq!(calc.result().unwrap().full(), "-1");
        calc.use_clipboard_number("－２").unwrap();
        assert_eq!(calc.result().unwrap().full(), "2");
        calc.clipboard_mode = ClipboardMode::Divide;
        calc.use_clipboard_number("＋２").unwrap();
        assert_eq!(calc.result().unwrap().full(), "1");
    }

    #[test]
    fn clipboard_failures_keep_expression_result_and_undo() {
        let mut calc = Calculator::default();
        calc.enter("100");
        calc.clipboard_mode = ClipboardMode::Divide;
        calc.use_clipboard_number("2").unwrap();
        calc.confirm(calc.result().unwrap());
        calc.show_full = true;
        let previous = calc.expression.clone();
        for text in ["0", "-0", "0.00", "abc", "1+2"] {
            assert!(calc.use_clipboard_number(text).is_err());
            assert_eq!(calc.expression, previous);
            assert_eq!(calc.result().unwrap().full(), "50");
            assert!(calc.confirmed.is_some());
            assert!(calc.show_full);
        }
        assert!(calc.undo_clipboard());
        assert_eq!(calc.expression, "100");
        assert!(!calc.can_undo_clipboard());
        calc.enter("12*");
        assert!(calc.use_clipboard_number("2").is_err());
        assert_eq!(calc.expression, "12*");
        assert!(!calc.can_undo_clipboard());
        calc.enter("79228162514264337593543950335");
        calc.clipboard_mode = ClipboardMode::Add;
        assert!(calc.use_clipboard_number("1").is_err());
        assert_eq!(calc.expression, "79228162514264337593543950335");
    }

    #[test]
    fn clipboard_undo_restores_precision_confirmation_and_clear_resets_it() {
        let mut calc = Calculator::default();
        calc.enter("1/3");
        calc.confirm(calc.result().unwrap());
        let answer = calc.confirmed.clone();
        calc.first_input("*", false);
        calc.expression.push_str("*3");
        calc.confirm(calc.result().unwrap());
        let previous = calc.expression.clone();
        let confirmed = calc.confirmed.clone();
        calc.show_full = true;
        calc.clipboard_mode = ClipboardMode::Multiply;
        calc.use_clipboard_number("2").unwrap();
        assert!(calc.result().unwrap().approximate);
        assert!(calc.undo_clipboard());
        assert_eq!(calc.expression, previous);
        assert_eq!(calc.confirmed, confirmed);
        assert!(calc.continuation_approximate);
        assert!(calc.show_full);
        assert!(answer.unwrap().approximate);
        calc.use_clipboard_number("2").unwrap();
        calc.clear_expression();
        assert!(!calc.can_undo_clipboard());
        assert!(!calc.continuation_approximate);
        assert!(!calc.show_full);
        assert_eq!(calc.clipboard_mode, ClipboardMode::Multiply);
        calc.use_clipboard_number("0").unwrap();
        assert_eq!(calc.result().unwrap().full(), "0");
        assert!(!calc.result().unwrap().approximate);
        calc.enter(" ");
        calc.continuation_approximate = true;
        calc.use_clipboard_number("2").unwrap();
        assert!(!calc.result().unwrap().approximate);
        assert!(calc.undo_clipboard());
        assert!(calc.continuation_approximate);
    }

    #[test]
    fn clipboard_insert_and_long_runs_remain_usable() {
        let mut calc = Calculator::default();
        calc.enter("12+");
        calc.use_clipboard_number("30").unwrap();
        assert_eq!(calc.expression, "12+30");
        assert!(calc.undo_clipboard());
        assert_eq!(calc.expression, "12+");
        calc.clear_expression();
        for mode in [
            ClipboardMode::Add,
            ClipboardMode::Subtract,
            ClipboardMode::Multiply,
            ClipboardMode::Divide,
        ] {
            calc.clear_expression();
            calc.clipboard_mode = mode;
            for _ in 0..200 {
                calc.use_clipboard_number("1").unwrap();
            }
            assert!(calc.result().is_ok());
            assert_eq!(calc.clipboard_steps.len(), 100);
            calc.reset_clipboard_undo();
            assert!(!calc.can_undo_clipboard());
        }
        calc.enter(&"1".repeat(4096));
        calc.clipboard_mode = ClipboardMode::Insert;
        assert!(calc.use_clipboard_number("2").is_err());
        assert_eq!(calc.expression.len(), 4096);
    }

    #[test]
    fn arithmetic_and_precedence() {
        for (expression, expected) in [
            ("128*3+56", "440"),
            ("0.1+0.2", "0.3"),
            ("200+10%", "200.1"),
            ("200*(1+10%)", "220"),
            ("-(-3)*2", "6"),
            ("１２０÷（２＋４）", "20"),
            ("1e-3*1000", "1"),
            (".5+0.50", "1"),
            ("8/4/2", "1"),
            ("1/8", "0.125"),
        ] {
            assert_eq!(
                evaluate(expression).unwrap().full(),
                expected,
                "{expression}"
            );
        }
        assert!(evaluate("1/3").unwrap().approximate);
        assert!(!evaluate("1/8").unwrap().approximate);
    }
    #[test]
    fn scientific_and_grouped_numbers() {
        for (text, expected) in [
            ("8,007.00", "8007"),
            ("1,234,567.89", "1234567.89"),
            (" -8,007.00 ", "-8007"),
            ("+1,000", "1000"),
            ("1.2e3", "1200"),
            ("1.2E+3", "1200"),
            ("1.2E-3", "0.0012"),
            ("8,007e2", "800700"),
            ("-1,234.5e-2", "-12.345"),
            ("８，００７．００", "8007"),
        ] {
            assert!(is_number(text), "{text}");
            let answer = evaluate(text).unwrap();
            assert_eq!(answer.full(), expected, "{text}");
            assert!(!answer.approximate, "{text}");
        }
        for (expression, expected) in [
            ("8,007.00+1.2e3", "9207"),
            ("(1,000-2.5e2)/1.5E+1", "50"),
            ("1,000*10%", "100"),
        ] {
            assert!(!is_number(expression), "{expression}");
            assert_eq!(
                evaluate(expression).unwrap().full(),
                expected,
                "{expression}"
            );
        }
    }
    #[test]
    fn rejects_malformed_number_formats() {
        for text in [
            "8,07",
            "1234,567",
            "1,23,456",
            ",123",
            "1,",
            "1,,000",
            "1,000.0,1",
            "1.000,00",
            "1e3,000",
            "1,000e",
            "1,000e+",
            "1,000e-",
            "1,000e1.5",
            "1,000..0",
            "1 000",
            "--1",
            "",
            "1e100",
            "999,999,999,999,999,999,999,999,999,999",
        ] {
            assert!(!is_number(text), "{text}");
        }
        for text in ["8,07", "1234,567", "1,000.0,1", "1e3,000", "1,000..0"] {
            assert!(evaluate(text).is_err(), "{text}");
        }
        for text in ["1e", "1e+", "1e-", "1,000e", "1,000e+", "1,000e-"] {
            assert!(evaluate(text).unwrap_err().incomplete, "{text}");
        }
    }
    #[test]
    fn rejects_invalid_and_bounded_inputs() {
        for expression in [
            "1/0",
            "2(3+4)",
            "1\n+2",
            "1=2",
            "3..4",
            "1e",
            "2%%",
            "999999999999999999999999999999999",
            "1e-28/10",
        ] {
            assert!(evaluate(expression).is_err(), "{expression}");
        }
        assert!(evaluate("12*").unwrap_err().incomplete);
        assert!(evaluate("(1+2").unwrap_err().incomplete);
        assert!(evaluate(&format!("{}1{}", "(".repeat(65), ")".repeat(65))).is_err());
        assert!(evaluate(&"1".repeat(4097)).is_err());
        assert_eq!(
            evaluate(&format!("{}1", "-".repeat(4000))).unwrap().full(),
            "1"
        );
    }
    #[test]
    fn mode_and_history() {
        assert_eq!(expression_query("＝1+2"), Some("1+2"));
        assert_eq!(expression_query("a=1"), None);
        assert_eq!(expression_query("\\=SUM"), None);
        let mut calc = Calculator::default();
        calc.enter("1+2");
        calc.confirm(evaluate(&calc.expression).unwrap());
        calc.confirm(evaluate(&calc.expression).unwrap());
        assert_eq!(calc.history.len(), 1);
        calc.leave();
        assert_eq!(calc.draft, "1+2");
        calc.enter("");
        assert!(calc.expression.is_empty());
        assert_eq!(calc.history.len(), 1);
        for i in 0..60 {
            calc.expression = i.to_string();
            calc.confirm(evaluate(&calc.expression).unwrap());
        }
        assert_eq!(calc.history.len(), 50);
    }
    #[test]
    fn continuation_uses_full_precision_and_paste_starts_fresh() {
        let mut calc = Calculator::default();
        calc.enter("1/3");
        calc.confirm(calc.result().unwrap());
        assert!(calc.first_input("*", false));
        calc.expression.push_str("*3");
        assert!(calc.result().unwrap().approximate);
        assert!(calc
            .expression
            .starts_with("(0.3333333333333333333333333333)"));
        calc.confirm(calc.result().unwrap());
        calc.first_input("-5", true);
        assert!(calc.expression.is_empty());
        assert!(!calc.continuation_approximate);
        calc.expression.push_str("-5");
        assert_eq!(calc.result().unwrap().full(), "-5");
        assert!(!calc.first_input("2", false));
    }
}
