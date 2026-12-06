//! Formulas: text starting with `=` must be one expression of numbers, strings, cell references, ranges, function calls and operators; other text is a plain value.

/// Where a formula stops making sense: the 1-based character it fails at, or `None` when it parses or is a plain value.
pub fn error(text: &str) -> Option<usize> {
    let body = text.strip_prefix('=')?;
    let chars: Vec<char> = body.chars().collect();
    let mut p = Parser { chars, at: 0 };
    let result = p.expr().and_then(|()| {
        p.space();
        if p.at == p.chars.len() {
            Ok(())
        } else {
            Err(p.at)
        }
    });
    result.err().map(|at| at + 2)
}

/// Deepest nesting of parentheses and unary signs; deeper input fails rather than overflowing the stack.
const DEPTH: usize = 64;

struct Parser {
    chars: Vec<char>,
    at: usize,
}

type Step = Result<(), usize>;

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.space();
        let hit = self.peek() == Some(c);
        if hit {
            self.at += 1;
        }
        hit
    }

    fn expr(&mut self) -> Step {
        self.binary(0, 0)
    }

    /// Operators by precedence: comparisons, `&`, `+ -`, `* /`, `^`.
    fn binary(&mut self, level: usize, depth: usize) -> Step {
        if level == 5 {
            return self.unary(depth);
        }
        self.binary(level + 1, depth)?;
        while self.operator(level) {
            self.binary(level + 1, depth)?;
        }
        Ok(())
    }

    fn operator(&mut self, level: usize) -> bool {
        self.space();
        let (a, b) = (self.peek(), self.chars.get(self.at + 1).copied());
        let len = match (level, a, b) {
            (0, Some('<'), Some('=' | '>')) | (0, Some('>'), Some('=')) => 2,
            (0, Some('=' | '<' | '>'), _) | (1, Some('&'), _) => 1,
            (2, Some('+' | '-'), _) | (3, Some('*' | '/'), _) | (4, Some('^'), _) => 1,
            _ => 0,
        };
        self.at += len;
        len > 0
    }

    fn unary(&mut self, depth: usize) -> Step {
        if depth >= DEPTH {
            return Err(self.at);
        }
        if self.eat('-') || self.eat('+') {
            return self.unary(depth + 1);
        }
        self.primary(depth)
    }

    fn primary(&mut self, depth: usize) -> Step {
        self.space();
        match self.peek() {
            Some('(') => {
                self.at += 1;
                self.binary(0, depth + 1)?;
                if self.eat(')') { Ok(()) } else { Err(self.at) }
            }
            Some('"') => self.string(),
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_ascii_alphabetic() || c == '$' => self.name(depth),
            _ => Err(self.at),
        }
    }

    fn string(&mut self) -> Step {
        let start = self.at;
        self.at += 1;
        while let Some(c) = self.peek() {
            self.at += 1;
            if c == '"' {
                if self.peek() == Some('"') {
                    self.at += 1;
                } else {
                    return Ok(());
                }
            }
        }
        Err(start)
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        self.at - start
    }

    fn number(&mut self) -> Step {
        let start = self.at;
        let whole = self.digits();
        let frac = if self.peek() == Some('.') {
            self.at += 1;
            self.digits()
        } else {
            0
        };
        if whole + frac == 0 {
            return Err(start);
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.at += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.at += 1;
            }
            if self.digits() == 0 {
                return Err(self.at);
            }
        }
        Ok(())
    }

    /// A cell (`B3`, `$B$3`), a range of two cells, a function call or `TRUE`/`FALSE`.
    fn name(&mut self, depth: usize) -> Step {
        let start = self.at;
        if self.cell() {
            if self.eat(':') {
                self.space();
                return if self.cell() { Ok(()) } else { Err(self.at) };
            }
            return Ok(());
        }
        self.at = start;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
        {
            self.at += 1;
        }
        let word: String = self.chars[start..self.at].iter().collect();
        if self.eat('(') {
            if self.eat(')') {
                return Ok(());
            }
            loop {
                self.binary(0, depth + 1)?;
                if self.eat(')') {
                    return Ok(());
                }
                if !self.eat(',') {
                    return Err(self.at);
                }
            }
        }
        if matches!(word.to_ascii_uppercase().as_str(), "TRUE" | "FALSE") {
            Ok(())
        } else {
            Err(start)
        }
    }

    /// Letters then digits, each optionally after `$`, with nothing word-like following.
    fn cell(&mut self) -> bool {
        let start = self.at;
        if self.peek() == Some('$') {
            self.at += 1;
        }
        let letters = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.at += 1;
        }
        if self.at == letters || self.at - letters > 3 {
            self.at = start;
            return false;
        }
        if self.peek() == Some('$') {
            self.at += 1;
        }
        let ok = self.digits() > 0
            && !self
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '(' || c == '_');
        if !ok {
            self.at = start;
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_formulas_and_plain_values_pass() {
        for ok in [
            "=SUM(B2:B6)",
            "=$A$1*2+B3^2",
            "=IF(A1>=10, \"loud\", \"quiet\")",
            "=-(1.5e3 - .5)",
            "=AVERAGE(B2:B6, C2)&\" dB\"",
            "=NOW()",
            "=A1<>B1",
            "=TRUE",
            "plain text",
            "120",
            "",
        ] {
            assert_eq!(error(ok), None, "{ok}");
        }
    }

    #[test]
    fn errors_point_at_the_failing_character() {
        assert_eq!(error("="), Some(2));
        assert_eq!(error("=1+"), Some(4));
        assert_eq!(error("=SUM(B2:B6"), Some(11));
        assert_eq!(error("=SUM(B2:)"), Some(9));
        assert_eq!(error("=1 2"), Some(4));
        assert_eq!(error("=\"open"), Some(2));
        assert_eq!(error("=WORD"), Some(2));
        assert_eq!(error("=1e"), Some(4));
        assert_eq!(error("=é"), Some(2));
    }

    #[test]
    fn deep_nesting_fails_without_overflow() {
        let deep = format!("={}1", "(".repeat(5000));
        assert!(error(&deep).is_some());
        let signs = format!("={}1", "-".repeat(5000));
        assert!(error(&signs).is_some());
    }
}
