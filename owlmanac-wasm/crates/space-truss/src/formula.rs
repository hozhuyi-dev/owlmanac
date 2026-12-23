//! The depth formula a reader writes, such as `a + b*(1-s)`. `u`, `v` and `s` say where on the roof
//! it's being asked; every other letter is a parameter.

use std::fmt;

/// Where on the roof: `u` and `v` across it, `s` from 0 at a support to 1 at the furthest point.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub u: f64,
    pub v: f64,
    pub s: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaError {
    /// Something that can't go here, and its position in the formula, from 0.
    Unexpected(char, usize),
    UnknownFunction(String),
    Unfinished,
    TooLong,
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Unexpected(sign, at) => write!(f, "“{sign}” can't go at character {}", at + 1),
            Self::UnknownFunction(name) => write!(f, "there's no function called “{name}”"),
            Self::Unfinished => write!(f, "something is missing at the end"),
            Self::TooLong => write!(f, "it's longer than {LONGEST} characters"),
        }
    }
}

impl std::error::Error for FormulaError {}

/// Also bounds how deeply brackets nest, so reading a formula can't exhaust the stack.
const LONGEST: usize = 200;

#[derive(Clone, Debug)]
enum Term {
    Number(f64),
    U,
    V,
    S,
    Parameter(usize),
    Negate(Box<Term>),
    Pair(char, Box<Term>, Box<Term>),
    Call(Function, Box<Term>),
}

#[derive(Clone, Copy, Debug)]
enum Function {
    Sin,
    Cos,
    Sqrt,
    Abs,
}

#[derive(Clone, Debug)]
pub struct Formula {
    term: Term,
    parameters: Vec<char>,
}

impl Formula {
    pub fn parse(text: &str) -> Result<Self, FormulaError> {
        if text.len() > LONGEST {
            return Err(FormulaError::TooLong);
        }
        let mut parser = Parser {
            text: text.chars().collect(),
            at: 0,
            parameters: Vec::new(),
        };
        let mut term = parser.sum()?;
        if let Some(extra) = parser.peek() {
            return Err(FormulaError::Unexpected(extra, parser.at));
        }
        // Parameters go by letter, not by where they first appear.
        let found = parser.parameters;
        let mut parameters = found.clone();
        parameters.sort_unstable();
        renumber(&mut term, &|old| {
            parameters.binary_search(&found[old]).expect("same letters")
        });
        Ok(Self { term, parameters })
    }

    /// The letters that need values, in alphabetical order.
    pub fn parameters(&self) -> &[char] {
        &self.parameters
    }

    /// The formula's value, with one value per parameter.
    pub fn at(&self, place: Place, values: &[f64]) -> f64 {
        assert_eq!(
            values.len(),
            self.parameters.len(),
            "one value per parameter"
        );
        value(&self.term, place, values)
    }
}

fn renumber(term: &mut Term, to: &impl Fn(usize) -> usize) {
    match term {
        Term::Parameter(at) => *at = to(*at),
        Term::Negate(a) | Term::Call(_, a) => renumber(a, to),
        Term::Pair(_, a, b) => {
            renumber(a, to);
            renumber(b, to);
        }
        Term::Number(_) | Term::U | Term::V | Term::S => {}
    }
}

fn value(term: &Term, place: Place, values: &[f64]) -> f64 {
    match term {
        Term::Number(number) => *number,
        Term::U => place.u,
        Term::V => place.v,
        Term::S => place.s,
        Term::Parameter(at) => values[*at],
        Term::Negate(a) => -value(a, place, values),
        Term::Pair(sign, a, b) => {
            let (a, b) = (value(a, place, values), value(b, place, values));
            match sign {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => a / b,
                _ => a.powf(b),
            }
        }
        Term::Call(function, a) => {
            let a = value(a, place, values);
            match function {
                Function::Sin => a.sin(),
                Function::Cos => a.cos(),
                Function::Sqrt => a.sqrt(),
                Function::Abs => a.abs(),
            }
        }
    }
}

struct Parser {
    text: Vec<char>,
    at: usize,
    parameters: Vec<char>,
}

impl Parser {
    fn peek(&mut self) -> Option<char> {
        while self.text.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }

    fn take(&mut self, signs: &[char]) -> Option<char> {
        let next = self.peek().filter(|c| signs.contains(c))?;
        self.at += 1;
        Some(next)
    }

    fn expect(&mut self, sign: char) -> Result<(), FormulaError> {
        match self.take(&[sign]) {
            Some(_) => Ok(()),
            None => Err(self.unexpected()),
        }
    }

    fn unexpected(&mut self) -> FormulaError {
        match self.peek() {
            Some(c) => FormulaError::Unexpected(c, self.at),
            None => FormulaError::Unfinished,
        }
    }

    fn sum(&mut self) -> Result<Term, FormulaError> {
        let mut term = self.product()?;
        while let Some(sign) = self.take(&['+', '-']) {
            term = Term::Pair(sign, Box::new(term), Box::new(self.product()?));
        }
        Ok(term)
    }

    fn product(&mut self) -> Result<Term, FormulaError> {
        let mut term = self.signed()?;
        while let Some(sign) = self.take(&['*', '/']) {
            term = Term::Pair(sign, Box::new(term), Box::new(self.signed()?));
        }
        Ok(term)
    }

    /// A minus sign binds looser than a power, so `-a^2` is `-(a^2)`.
    fn signed(&mut self) -> Result<Term, FormulaError> {
        if self.take(&['-']).is_some() {
            return Ok(Term::Negate(Box::new(self.signed()?)));
        }
        let base = self.atom()?;
        match self.take(&['^']) {
            Some(sign) => Ok(Term::Pair(sign, Box::new(base), Box::new(self.signed()?))),
            None => Ok(base),
        }
    }

    fn atom(&mut self) -> Result<Term, FormulaError> {
        if self.take(&['(']).is_some() {
            let term = self.sum()?;
            self.expect(')')?;
            return Ok(term);
        }
        match self.peek() {
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_ascii_lowercase() => self.name(),
            _ => Err(self.unexpected()),
        }
    }

    fn number(&mut self) -> Result<Term, FormulaError> {
        let start = self.at;
        let word = self.word(|c| c.is_ascii_digit() || c == '.');
        word.parse()
            .map(Term::Number)
            .map_err(|_| FormulaError::Unexpected(self.text[start], start))
    }

    fn name(&mut self) -> Result<Term, FormulaError> {
        let word = self.word(|c| c.is_ascii_lowercase());
        let function = match word.as_str() {
            "u" => return Ok(Term::U),
            "v" => return Ok(Term::V),
            "s" => return Ok(Term::S),
            "sin" => Function::Sin,
            "cos" => Function::Cos,
            "sqrt" => Function::Sqrt,
            "abs" => Function::Abs,
            _ if word.len() == 1 => {
                let letter = word.chars().next().expect("one letter");
                let known = self.parameters.iter().position(|&p| p == letter);
                return Ok(Term::Parameter(known.unwrap_or_else(|| {
                    self.parameters.push(letter);
                    self.parameters.len() - 1
                })));
            }
            _ => return Err(FormulaError::UnknownFunction(word)),
        };
        self.expect('(')?;
        let inside = self.sum()?;
        self.expect(')')?;
        Ok(Term::Call(function, Box::new(inside)))
    }

    fn word(&mut self, belongs: impl Fn(char) -> bool) -> String {
        let start = self.at;
        while self.text.get(self.at).is_some_and(|&c| belongs(c)) {
            self.at += 1;
        }
        self.text[start..self.at].iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIDDLE: Place = Place {
        u: 0.5,
        v: 0.5,
        s: 1.0,
    };

    fn at_middle(text: &str, values: &[f64]) -> f64 {
        Formula::parse(text).unwrap().at(MIDDLE, values)
    }

    #[test]
    fn reads_the_presets() {
        assert_eq!(at_middle("a", &[1.5]), 1.5);
        assert_eq!(at_middle("a + b*16*u*(1-u)*v*(1-v)", &[1.0, 0.5]), 1.5);
        assert_eq!(at_middle("a + b*(1-s)", &[1.0, 0.5]), 1.0);
    }

    #[test]
    fn follows_the_usual_order_of_operations() {
        assert_eq!(at_middle("-2^2", &[]), -4.0);
        assert_eq!(at_middle("2^3^2", &[]), 512.0);
        assert_eq!(at_middle("8/2/2 - 1", &[]), 1.0);
        assert_eq!(at_middle("sqrt(abs(-9)) * 2", &[]), 6.0);
    }

    #[test]
    fn parameters_go_by_letter() {
        let formula = Formula::parse("c - b*a + c").unwrap();
        assert_eq!(formula.parameters(), ['a', 'b', 'c']);
        assert_eq!(formula.at(MIDDLE, &[2.0, 3.0, 10.0]), 14.0);
    }

    #[test]
    fn says_what_is_wrong() {
        let error = |text| Formula::parse(text).unwrap_err();
        assert_eq!(error("a +"), FormulaError::Unfinished);
        assert_eq!(error("2 a"), FormulaError::Unexpected('a', 2));
        assert_eq!(error("(a"), FormulaError::Unfinished);
        assert_eq!(error("1.2.3"), FormulaError::Unexpected('1', 0));
        assert_eq!(error("tan(a)"), FormulaError::UnknownFunction("tan".into()));
        assert_eq!(error(&"(".repeat(500)), FormulaError::TooLong);
    }
}
