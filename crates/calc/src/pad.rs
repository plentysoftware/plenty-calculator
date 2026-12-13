//! The main screen's sum and what each key does (0.20.4's `MainActivity`, "what the keys do"): after an answer a digit
//! starts a new sum and an operator carries on from it; × then − is a minus number; brackets close themselves.

use crate::paste::Pasted;
use crate::show::{keys_for, show};
use crate::{
    evaluate, is_digit_key, is_op, looks_finished, Num, Why, ADD, CLOSE, EXP, MAX_KEYS, OPEN, POW,
    SUB,
};

/// The sum on the main screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pad {
    /// The keys typed.
    pub keys: Vec<String>,
    /// The last answer (Ans, carrying on).
    pub answer: Option<Num>,
    /// Whether the answer is showing.
    pub shown: bool,
    /// The finished sum, as it read.
    pub done: String,
    /// Why the last = didn't work out.
    pub problem: Option<Why>,
}

/// What a finished sum gives the app: the sum as it reads, its keys and answer (for History).
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    /// The sum as it read.
    pub sum: String,
    /// Its keys.
    pub keys: Vec<String>,
    /// The answer.
    pub answer: Num,
}

impl Pad {
    fn ans(&self) -> Num {
        self.answer.unwrap_or(Num::ZERO)
    }

    fn room(&self, n: usize) -> bool {
        self.keys.len() + n <= MAX_KEYS
    }

    fn start_fresh(&mut self, from_answer: bool) {
        if !self.shown {
            return;
        }
        self.keys.clear();
        if from_answer {
            self.keys = keys_for(&self.ans());
        }
        self.shown = false;
    }

    /// The digits being typed (back to the last operator), with E and its minus.
    fn current_number(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        let n = self.keys.len();
        for (i, k) in self.keys.iter().enumerate().rev() {
            let built: String = out.iter().rev().map(String::as_str).collect();
            if is_digit_key(k) {
                out.push(k.clone());
            } else if k == EXP {
                out.push("E".into());
            } else if k == SUB
                && !built.starts_with('E')
                && i.checked_sub(1)
                    .and_then(|p| self.keys.get(p))
                    .is_some_and(|p| p == EXP)
            {
                out.push(k.clone());
            } else {
                break;
            }
            let _ = n;
        }
        out.iter().rev().map(String::as_str).collect()
    }

    /// A bracket or other plain key.
    pub fn add(&mut self, k: &str) {
        self.start_fresh(k == CLOSE);
        if self.room(1) {
            self.keys.push(k.into());
        }
    }

    /// A digit: 0 then 5 is 5, not 05.
    pub fn digit(&mut self, d: &str) {
        self.start_fresh(false);
        if self.current_number() == "0" && self.keys.last().is_some_and(|k| k == "0") {
            self.keys.pop();
        }
        if self.room(1) {
            self.keys.push(d.into());
        }
    }

    /// The decimal point.
    pub fn point(&mut self) {
        self.start_fresh(false);
        let n = self.current_number();
        if n.contains('.') || n.contains('E') || !self.room(2) {
            return;
        }
        if n.is_empty() {
            self.keys.push("0".into());
        }
        self.keys.push(".".into());
    }

    /// EE: times ten to the.
    pub fn exponent(&mut self) {
        self.start_fresh(true);
        let n = self.current_number();
        if n.is_empty() || n.contains('E') || !self.room(1) {
            return;
        }
        self.keys.push(EXP.into());
    }

    /// + − × ÷ ^.
    pub fn operator(&mut self, op: &str) {
        self.start_fresh(true);
        if !self.room(2) {
            return;
        }
        match self.keys.last().cloned() {
            None => {
                if op == SUB {
                    self.keys.push(op.into());
                } else {
                    self.keys = keys_for(&self.ans());
                    self.keys.push(op.into());
                }
            }
            Some(last) if is_op(&last) => {
                // × then − is "times minus" (a negative number); otherwise the new operator replaces the old one
                if op == SUB && last != SUB && last != ADD {
                    self.keys.push(op.into());
                } else {
                    self.keys.pop();
                    if self.keys.last().is_some_and(|k| is_op(k)) {
                        self.keys.pop();
                    }
                    if !self.keys.is_empty() || op == SUB {
                        self.keys.push(op.into());
                    }
                }
            }
            Some(last) if last.ends_with('(') || last == EXP => {
                if op == SUB {
                    self.keys.push(op.into());
                }
            }
            Some(last) if last == "." => {
                self.keys.push("0".into());
                self.keys.push(op.into());
            }
            Some(_) => self.keys.push(op.into()),
        }
    }

    /// % ! ² ⁻¹: after a value only.
    pub fn postfix(&mut self, p: &str) {
        self.start_fresh(true);
        let Some(last) = self.keys.last() else { return };
        if is_op(last) || last.ends_with('(') || last == EXP || !self.room(1) {
            return;
        }
        self.keys.push(p.into());
    }

    /// sin( cos( ... √( abs( exp(.
    pub fn function(&mut self, f: &str) {
        self.start_fresh(false);
        if self.room(1) {
            self.keys.push(f.into());
        }
    }

    /// 10ˣ: "10^(".
    pub fn ten_to(&mut self) {
        self.start_fresh(false);
        if self.room(4) {
            self.keys.extend(["1", "0", POW, OPEN].map(String::from));
        }
    }

    /// π e Ans Rand.
    pub fn constant(&mut self, c: &str) {
        self.start_fresh(false);
        if self.room(1) {
            self.keys.push(c.into());
        }
    }

    /// The ( ) key: closes a bracket after a value when one is open, otherwise opens one.
    pub fn bracket(&mut self) {
        self.start_fresh(true);
        let open = self.keys.iter().filter(|k| k.ends_with('(')).count();
        let close = self.keys.iter().filter(|k| *k == CLOSE).count();
        let ends_value = self
            .keys
            .last()
            .is_some_and(|l| !is_op(l) && !l.ends_with('(') && l != EXP);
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
    }

    /// ⌫: one key back (after an answer, starts again).
    pub fn backspace(&mut self) {
        if self.shown {
            self.clear_all();
            return;
        }
        self.keys.pop();
    }

    /// AC.
    pub fn clear_all(&mut self) {
        self.keys.clear();
        self.shown = false;
        self.done.clear();
        self.problem = None;
    }

    /// The number on screen: the answer, or what the sum so far works out to.
    pub fn current_value(&self, degrees: bool) -> Option<Num> {
        if self.shown {
            return Some(self.ans());
        }
        if self.keys.is_empty() {
            return None;
        }
        evaluate(&self.keys, degrees, self.ans(), || 0.0).ok()
    }

    /// The answer as you type ("= 1,412.95" without the "= "), when the sum looks finished.
    pub fn preview(&self, degrees: bool) -> Option<Num> {
        if self.shown || !looks_finished(&self.keys) {
            return None;
        }
        evaluate(&self.keys, degrees, self.ans(), rand).ok()
    }

    /// =: works it out. Gives the finished sum for History, or sets the problem.
    pub fn equals(&mut self, degrees: bool, grouped: bool) -> Option<Done> {
        if self.shown || self.keys.is_empty() {
            return None;
        }
        match evaluate(&self.keys, degrees, self.ans(), rand) {
            Ok(v) => {
                let sum = show(&self.keys, grouped);
                let done = Done {
                    sum: sum.clone(),
                    keys: self.keys.clone(),
                    answer: v,
                };
                self.answer = Some(v);
                self.done = sum;
                self.shown = true;
                self.keys = keys_for(&v);
                Some(done)
            }
            Err(w) => {
                self.problem = Some(w);
                None
            }
        }
    }

    /// Puts a number in (memory recall, a converter's answer): after an operator or bracket it goes on the end,
    /// otherwise it starts a new sum.
    pub fn use_number(&mut self, v: Num) {
        let carry = !self.shown
            && self
                .keys
                .last()
                .is_some_and(|l| is_op(l) || l.ends_with('('));
        if !carry {
            self.keys.clear();
            self.shown = false;
        }
        let add = keys_for(&v);
        if self.room(add.len()) {
            self.keys.extend(add);
        }
        self.problem = None;
    }

    /// Pastes keys: after an operator or bracket they go on the end, otherwise they start a new sum. False when
    /// there isn't room ("That's too long to paste").
    pub fn paste(&mut self, p: Pasted) -> Result<(), Pasted> {
        let Pasted::Keys(k) = p else { return Err(p) };
        let carry = !self.shown
            && self
                .keys
                .last()
                .is_some_and(|l| is_op(l) || l.ends_with('(') || l == OPEN);
        if !carry {
            self.keys.clear();
            self.shown = false;
        }
        if !self.room(k.len()) {
            return Err(Pasted::TooLong);
        }
        self.keys.extend(k);
        self.problem = None;
        Ok(())
    }
}

/// Memory: M+ and M− add the number on screen (`sign` 1 or −1) to what's held. None when it would be too big.
pub fn memory_add(memory: Option<f64>, value: Num, sign: f64) -> Option<f64> {
    let m = crate::num::plus(memory.unwrap_or(0.0), sign * value.f64());
    m.is_finite().then_some(m)
}

fn rand() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    // a plain random number from the clock's nanoseconds (Rand needs no more than that)
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let x = n.wrapping_mul(2_654_435_761) ^ (n >> 13);
    f64::from(x % 1_000_000) / 1_000_000.0
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::show::format;
    use crate::{DIV, MUL, PCT};

    fn typed(p: &Pad) -> String {
        show(&p.keys, true)
    }

    #[test]
    fn typing_and_answers() {
        let mut p = Pad::default();
        for d in ["1", "2", "8", "4", "."] {
            p.digit(d);
        }
        p.point();
        p.digit("5");
        p.operator(ADD);
        p.digit("1");
        p.digit("0");
        p.postfix(PCT);
        assert_eq!(typed(&p), "1,284.5 + 10%");
        assert_eq!(format(&p.preview(true).unwrap(), None, true), "1,412.95");
        let done = p.equals(true, true).unwrap();
        assert_eq!(done.sum, "1,284.5 + 10%");
        assert!(p.shown);
        // an operator carries on from the answer; a digit starts again
        p.operator(MUL);
        assert_eq!(typed(&p), "1,412.95 ×");
        p.clear_all();
        p.digit("0");
        p.digit("5");
        assert_eq!(typed(&p), "5");
    }

    #[test]
    fn operators_brackets_and_problems() {
        let mut p = Pad::default();
        p.operator(DIV);
        assert_eq!(typed(&p), "0 ÷");
        p.operator(MUL);
        p.operator(SUB);
        p.digit("2");
        assert_eq!(typed(&p), "0 × −2");
        p.clear_all();
        p.bracket();
        p.digit("2");
        p.operator(ADD);
        p.digit("3");
        p.bracket();
        assert_eq!(typed(&p), "(2 + 3)");
        p.clear_all();
        p.digit("5");
        p.operator(DIV);
        p.digit("0");
        assert!(p.equals(true, true).is_none());
        assert_eq!(p.problem, Some(Why::DivideByZero));
        p.backspace();
        assert_eq!(typed(&p), "5 ÷");
        p.ten_to();
        p.digit("3");
        assert_eq!(format(&p.preview(true).unwrap(), None, true), "0.005");
    }

    #[test]
    fn memory_paste_and_numbers() {
        assert_eq!(memory_add(None, Num::int(5), 1.0), Some(5.0));
        assert_eq!(memory_add(Some(5.0), Num::int(2), -1.0), Some(3.0));
        assert_eq!(memory_add(Some(f64::MAX), Num::Float(f64::MAX), 1.0), None);
        let mut p = Pad::default();
        p.digit("1");
        p.digit("0");
        p.digit("0");
        p.operator(MUL);
        p.paste(crate::paste::from_text(Some("2.5"))).unwrap();
        assert_eq!(format(&p.preview(true).unwrap(), None, true), "250");
        assert_eq!(p.paste(Pasted::NotASum), Err(Pasted::NotASum));
        p.use_number(Num::int(7));
        assert_eq!(typed(&p), "7");
        p.digit("1");
        p.exponent();
        p.operator(SUB);
        p.digit("3");
        assert_eq!(format(&p.preview(true).unwrap(), None, true), "0.071");
        assert_eq!(p.current_value(true).unwrap().f64(), 0.071);
    }
}
