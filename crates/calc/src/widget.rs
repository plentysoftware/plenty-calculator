//! The sum on the home-screen widget (0.20.4's `WidgetSum.kt`): the same rules as the app's own keys (an operator
//! after an answer carries on from it, a digit starts afresh, × then − is a minus number).

use crate::show::{format, keys_for, show};
use crate::{
    evaluate, is_digit_key, is_op, looks_finished, Num, Why, CLOSE, MAX_KEYS, OPEN, PCT, SUB,
};

/// The widget's sum.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WidgetSum {
    /// The keys typed.
    pub keys: Vec<String>,
    /// The last answer.
    pub answer: Option<Num>,
    /// Whether the answer is showing.
    pub shown: bool,
    /// The finished sum, as it read.
    pub done: String,
    /// Why the last = didn't work out.
    pub problem: Option<Why>,
}

impl WidgetSum {
    fn room(&self, n: usize) -> bool {
        self.keys.len() + n <= MAX_KEYS
    }

    fn ans(&self) -> Num {
        self.answer.unwrap_or(Num::ZERO)
    }

    fn fresh(&mut self, carry: bool) {
        if !self.shown {
            return;
        }
        self.keys.clear();
        if carry {
            self.keys = keys_for(&self.ans());
        }
        self.shown = false;
    }

    fn number(&self) -> String {
        let n: Vec<&String> = self
            .keys
            .iter()
            .rev()
            .take_while(|k| is_digit_key(k))
            .collect();
        n.into_iter().rev().map(String::as_str).collect()
    }

    /// Presses `key`: "0".."9", ".", "+", "−", "×", "÷", "%", "( )", "del", "ac" or "=". True if = worked out.
    pub fn press(&mut self, key: &str) -> bool {
        self.problem = None;
        if key.len() == 1 && key.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            self.fresh(false);
            if self.number() == "0" {
                self.keys.pop();
            }
            if self.room(1) {
                self.keys.push(key.into());
            }
        } else if key == "." {
            self.fresh(false);
            if self.number().contains('.') || !self.room(2) {
                return false;
            }
            if self.number().is_empty() {
                self.keys.push("0".into());
            }
            self.keys.push(".".into());
        } else if is_op(key) {
            self.fresh(true);
            if !self.room(2) {
                return false;
            }
            match self.keys.last().cloned() {
                None => {
                    if key != SUB {
                        self.keys.push("0".into());
                    }
                    self.keys.push(key.into());
                }
                Some(last) if is_op(&last) => {
                    if key == SUB && last != SUB && last != crate::ADD {
                        self.keys.push(key.into());
                    } else {
                        self.keys.pop();
                        if self.keys.last().is_some_and(|k| is_op(k)) {
                            self.keys.pop();
                        }
                        if !self.keys.is_empty() || key == SUB {
                            self.keys.push(key.into());
                        }
                    }
                }
                Some(last) if last == OPEN => {
                    if key == SUB {
                        self.keys.push(key.into());
                    }
                }
                Some(last) if last == "." => {
                    self.keys.push("0".into());
                    self.keys.push(key.into());
                }
                Some(_) => self.keys.push(key.into()),
            }
        } else if key == PCT {
            self.fresh(true);
            let Some(last) = self.keys.last() else {
                return false;
            };
            if is_op(last) || last == OPEN || !self.room(1) {
                return false;
            }
            self.keys.push(PCT.into());
        } else if key == "( )" {
            self.fresh(true);
            let open = self.keys.iter().filter(|k| *k == OPEN).count();
            let close = self.keys.iter().filter(|k| *k == CLOSE).count();
            let ends_value = self.keys.last().is_some_and(|l| !is_op(l) && l != OPEN);
            if self.room(1) {
                self.keys.push(
                    if open > close && ends_value {
                        CLOSE
                    } else {
                        OPEN
                    }
                    .into(),
                );
            }
        } else if key == "del" {
            if self.shown {
                self.clear();
            } else {
                self.keys.pop();
            }
        } else if key == "ac" {
            self.clear();
        } else if key == "=" {
            if self.shown || self.keys.is_empty() {
                return false;
            }
            return match evaluate(&self.keys, true, self.ans(), || 0.0) {
                Ok(v) => {
                    self.done = show(&self.keys, true);
                    self.answer = Some(v);
                    self.shown = true;
                    self.keys = keys_for(&v);
                    true
                }
                Err(w) => {
                    self.problem = Some(w);
                    false
                }
            };
        }
        false
    }

    /// Starts again.
    pub fn clear(&mut self) {
        self.keys.clear();
        self.shown = false;
        self.done.clear();
        self.problem = None;
    }

    /// The small line: the finished sum, or the answer so far as you type.
    pub fn top(&self, grouped: bool) -> String {
        if self.shown {
            return format!("{} =", self.done);
        }
        if looks_finished(&self.keys) {
            if let Ok(v) = evaluate(&self.keys, true, self.ans(), || 0.0) {
                return format!("= {}", format(&v, None, grouped));
            }
        }
        String::new()
    }

    /// The big line: the answer, or the sum being typed.
    pub fn main(&self, grouped: bool) -> String {
        if self.shown {
            return format(&self.ans(), None, grouped);
        }
        let s = show(&self.keys, grouped);
        if s.is_empty() {
            "0".into()
        } else {
            s
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    fn press(w: &mut WidgetSum, keys: &[&str]) {
        for k in keys {
            w.press(k);
        }
    }

    #[test]
    fn types_and_works_out() {
        let mut w = WidgetSum::default();
        press(&mut w, &["1", "2", "×", "3"]);
        assert_eq!(w.main(true), "12 × 3");
        assert_eq!(w.top(true), "= 36");
        assert!(w.press("="));
        assert_eq!(w.main(true), "36");
        assert_eq!(w.top(true), "12 × 3 =");
        press(&mut w, &["+", "4", "="]);
        assert_eq!(w.main(true), "40");
        press(&mut w, &["7"]);
        assert_eq!(w.main(true), "7");
    }

    #[test]
    fn operators_and_brackets() {
        let mut w = WidgetSum::default();
        press(&mut w, &["+"]);
        assert_eq!(w.main(true), "0 +");
        press(&mut w, &["×"]);
        assert_eq!(w.main(true), "0 ×");
        press(&mut w, &["−", "2"]);
        assert_eq!(w.main(true), "0 × −2");
        w.clear();
        press(&mut w, &["( )", "2", "+", "3", "( )", "×", "4", "="]);
        assert_eq!(w.main(true), "20");
        w.clear();
        press(&mut w, &["2", "0", "0", "+", "1", "0", "%", "="]);
        assert_eq!(w.main(true), "220");
        w.clear();
        press(&mut w, &["0", "0", "5"]);
        assert_eq!(w.main(true), "5");
        press(&mut w, &[".", ".", "5"]);
        assert_eq!(w.main(true), "5.5");
    }

    #[test]
    fn problems_and_delete() {
        let mut w = WidgetSum::default();
        press(&mut w, &["5", "÷", "0"]);
        assert!(!w.press("="));
        assert_eq!(w.problem, Some(Why::DivideByZero));
        press(&mut w, &["del"]);
        assert_eq!(w.main(true), "5 ÷");
        press(&mut w, &["ac"]);
        assert_eq!(w.main(true), "0");
        assert_eq!(w.top(true), "");
    }
}
