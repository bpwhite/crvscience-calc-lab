// Copyright (C) 2026 CRV Science Network (https://crvscience.com)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://gnu.org>.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::{E, PI};

pub type EvalEnv = HashMap<String, f64>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MathFunc {
    Sin,
    Cos,
    Tan,
    Sec,
    Csc,
    Cot,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Exp,
    Ln,
    Sqrt,
    Abs,
}

impl MathFunc {
    pub fn from_ident(ident: &str) -> Option<Self> {
        match ident {
            "sin" => Some(Self::Sin),
            "cos" => Some(Self::Cos),
            "tan" => Some(Self::Tan),
            "sec" => Some(Self::Sec),
            "csc" => Some(Self::Csc),
            "cot" => Some(Self::Cot),
            "asin" | "arcsin" => Some(Self::Asin),
            "acos" | "arccos" => Some(Self::Acos),
            "atan" | "arctan" => Some(Self::Atan),
            "sinh" => Some(Self::Sinh),
            "cosh" => Some(Self::Cosh),
            "tanh" => Some(Self::Tanh),
            "exp" => Some(Self::Exp),
            "ln" | "log" => Some(Self::Ln),
            "sqrt" => Some(Self::Sqrt),
            "abs" => Some(Self::Abs),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Sec => "sec",
            Self::Csc => "csc",
            Self::Cot => "cot",
            Self::Asin => "asin",
            Self::Acos => "acos",
            Self::Atan => "atan",
            Self::Sinh => "sinh",
            Self::Cosh => "cosh",
            Self::Tanh => "tanh",
            Self::Exp => "exp",
            Self::Ln => "ln",
            Self::Sqrt => "sqrt",
            Self::Abs => "abs",
        }
    }

    pub fn apply(&self, v: f64) -> f64 {
        match self {
            Self::Sin => v.sin(),
            Self::Cos => v.cos(),
            Self::Tan => v.tan(),
            Self::Sec => 1.0 / v.cos(),
            Self::Csc => 1.0 / v.sin(),
            Self::Cot => v.cos() / v.sin(),
            Self::Asin => v.asin(),
            Self::Acos => v.acos(),
            Self::Atan => v.atan(),
            Self::Sinh => v.sinh(),
            Self::Cosh => v.cosh(),
            Self::Tanh => v.tanh(),
            Self::Exp => v.exp(),
            Self::Ln => {
                if v <= 0.0 {
                    f64::NAN
                } else {
                    v.ln()
                }
            }
            Self::Sqrt => {
                if v < 0.0 {
                    f64::NAN
                } else {
                    v.sqrt()
                }
            }
            Self::Abs => v.abs(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Const(f64),
    Pi,
    EulerE,
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Func(MathFunc, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' | '−' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' | '·' => {
                tokens.push(Token::Star);
                i += 1;
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '^' => {
                tokens.push(Token::Caret);
                i += 1;
            }
            '(' | '[' | '{' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' | ']' | '}' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            '|' => {
                return Err(
                    "Use abs(x) instead of vertical bars |x| for plain-text clarity.".to_string(),
                );
            }
            d if d.is_ascii_digit() || d == '.' => {
                let start = i;
                let mut seen_dot = d == '.';
                let mut seen_digit = d.is_ascii_digit();
                i += 1;
                while i < chars.len() {
                    let nc = chars[i];
                    if nc.is_ascii_digit() {
                        seen_digit = true;
                        i += 1;
                    } else if nc == '.' && !seen_dot {
                        seen_dot = true;
                        i += 1;
                    } else {
                        break;
                    }
                }
                if seen_digit && i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                    let mut exp_idx = i + 1;
                    if exp_idx < chars.len() && (chars[exp_idx] == '+' || chars[exp_idx] == '-') {
                        exp_idx += 1;
                    }
                    if exp_idx < chars.len() && chars[exp_idx].is_ascii_digit() {
                        while exp_idx < chars.len() && chars[exp_idx].is_ascii_digit() {
                            exp_idx += 1;
                        }
                        i = exp_idx;
                    }
                }
                let s: String = chars[start..i].iter().collect();
                let val = s
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid number literal '{}'", s))?;
                tokens.push(Token::Num(val));
            }
            a if a.is_ascii_alphabetic() || a == '_' || a == 'π' || a == 'θ' => {
                if a == 'π' {
                    tokens.push(Token::Ident("pi".to_string()));
                    i += 1;
                    continue;
                }
                if a == 'θ' {
                    tokens.push(Token::Ident("theta".to_string()));
                    i += 1;
                    continue;
                }
                let start = i;
                i += 1;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
                {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                tokens.push(Token::Ident(ident.to_lowercase()));
            }
            other => {
                return Err(format!("Unexpected character '{}' in expression", other));
            }
        }
    }

    if tokens.is_empty() {
        return Err("Expression cannot be empty.".to_string());
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn starts_implicit_mul(&self) -> bool {
        matches!(
            self.peek(),
            Some(Token::Num(_)) | Some(Token::Ident(_)) | Some(Token::LParen)
        )
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    let rhs = self.parse_term()?;
                    lhs = Expr::Add(Box::new(lhs), Box::new(rhs));
                }
                Token::Minus => {
                    self.next();
                    let rhs = self.parse_term()?;
                    lhs = Expr::Sub(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.next();
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Mul(Box::new(lhs), Box::new(rhs));
                }
                Some(Token::Slash) => {
                    self.next();
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Div(Box::new(lhs), Box::new(rhs));
                }
                _ if self.starts_implicit_mul() => {
                    let rhs = self.parse_power()?;
                    lhs = Expr::Mul(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                let inner = self.parse_unary()?;
                Ok(Expr::Neg(Box::new(inner)))
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_atom()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exponent = self.parse_unary()?;
            Ok(Expr::Pow(Box::new(base), Box::new(exponent)))
        } else {
            Ok(base)
        }
    }

    fn parse_atom(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Token::Num(v)) => Ok(Expr::Const(v)),
            Some(Token::Ident(name)) => {
                if let Some(func) = MathFunc::from_ident(&name) {
                    if !matches!(self.peek(), Some(Token::LParen)) {
                        return Err(format!(
                            "Function '{}' requires parentheses, e.g. {}(x).",
                            name, name
                        ));
                    }
                    self.next();
                    let arg = self.parse_expr()?;
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err(format!("Missing closing ')' after {}(...", name));
                    }
                    // Support standard shorthand like sin(x)^2 or even sin^2(x) when written cleanly
                    Ok(Expr::Func(func, Box::new(arg)))
                } else if name == "pi" {
                    Ok(Expr::Pi)
                } else if name == "e" {
                    Ok(Expr::EulerE)
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Token::LParen) => {
                let inner = self.parse_expr()?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err("Unmatched opening parenthesis '('.".to_string());
                }
                Ok(inner)
            }
            Some(other) => Err(format!("Unexpected token {:?} while parsing.", other)),
            None => Err("Unexpected end of expression.".to_string()),
        }
    }
}

impl Expr {
    pub fn parse(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        // Allow optional leading "y =" or "f(x) =" if learner types an equation LHS
        let rhs = if let Some(idx) = trimmed.find('=') {
            trimmed[idx + 1..].trim()
        } else {
            trimmed
        };
        let tokens = tokenize(rhs)?;
        let mut parser = Parser::new(tokens);
        let expr = parser.parse_expr()?;
        if parser.peek().is_some() {
            return Err("Trailing unexpected characters at end of expression.".to_string());
        }
        Ok(expr)
    }

    pub fn eval(&self, env: &EvalEnv) -> f64 {
        match self {
            Self::Const(v) => *v,
            Self::Pi => PI,
            Self::EulerE => E,
            Self::Var(name) => env.get(name).copied().unwrap_or(f64::NAN),
            Self::Neg(a) => -a.eval(env),
            Self::Add(a, b) => a.eval(env) + b.eval(env),
            Self::Sub(a, b) => a.eval(env) - b.eval(env),
            Self::Mul(a, b) => a.eval(env) * b.eval(env),
            Self::Div(a, b) => {
                let denom = b.eval(env);
                if denom.abs() < 1e-14 {
                    f64::NAN
                } else {
                    a.eval(env) / denom
                }
            }
            Self::Pow(base, exp) => {
                let bv = base.eval(env);
                let ev = exp.eval(env);
                if bv < 0.0 {
                    let rounded = ev.round();
                    if (ev - rounded).abs() < 1e-12 {
                        bv.powi(rounded as i32)
                    } else {
                        f64::NAN
                    }
                } else if bv == 0.0 && ev <= 0.0 {
                    if ev == 0.0 {
                        1.0
                    } else {
                        f64::NAN
                    }
                } else {
                    bv.powf(ev)
                }
            }
            Self::Func(f, inner) => f.apply(inner.eval(env)),
        }
    }

    pub fn eval_1d(&self, var: &str, x: f64) -> f64 {
        let mut env = EvalEnv::new();
        env.insert(var.to_string(), x);
        self.eval(&env)
    }

    pub fn eval_2d(&self, x: f64, y: f64) -> f64 {
        let mut env = EvalEnv::new();
        env.insert("x".to_string(), x);
        env.insert("y".to_string(), y);
        self.eval(&env)
    }

    pub fn contains_var(&self, target: &str) -> bool {
        match self {
            Self::Const(_) | Self::Pi | Self::EulerE => false,
            Self::Var(v) => v == target,
            Self::Neg(a) | Self::Func(_, a) => a.contains_var(target),
            Self::Add(a, b)
            | Self::Sub(a, b)
            | Self::Mul(a, b)
            | Self::Div(a, b)
            | Self::Pow(a, b) => a.contains_var(target) || b.contains_var(target),
        }
    }

    /// Collects sorted, deduplicated variable identifiers appearing in the AST that are not in `allowed`.
    pub fn unknown_vars(&self, allowed: &[&str]) -> Vec<String> {
        fn walk(node: &Expr, allowed: &[&str], out: &mut std::collections::BTreeSet<String>) {
            match node {
                Expr::Const(_) | Expr::Pi | Expr::EulerE => {}
                Expr::Var(v) => {
                    if !allowed.iter().any(|&a| a == v) {
                        out.insert(v.clone());
                    }
                }
                Expr::Neg(a) | Expr::Func(_, a) => walk(a, allowed, out),
                Expr::Add(a, b)
                | Expr::Sub(a, b)
                | Expr::Mul(a, b)
                | Expr::Div(a, b)
                | Expr::Pow(a, b) => {
                    walk(a, allowed, out);
                    walk(b, allowed, out);
                }
            }
        }
        let mut set = std::collections::BTreeSet::new();
        walk(self, allowed, &mut set);
        set.into_iter().collect()
    }

    pub fn differentiate(&self, var: &str) -> Self {
        let raw = match self {
            Self::Const(_) | Self::Pi | Self::EulerE => Self::Const(0.0),
            Self::Var(v) => {
                if v == var {
                    Self::Const(1.0)
                } else {
                    Self::Const(0.0)
                }
            }
            Self::Neg(a) => Self::Neg(Box::new(a.differentiate(var))),
            Self::Add(a, b) => Self::Add(
                Box::new(a.differentiate(var)),
                Box::new(b.differentiate(var)),
            ),
            Self::Sub(a, b) => Self::Sub(
                Box::new(a.differentiate(var)),
                Box::new(b.differentiate(var)),
            ),
            Self::Mul(a, b) => {
                let da = a.differentiate(var);
                let db = b.differentiate(var);
                Self::Add(
                    Box::new(Self::Mul(Box::new(da), b.clone())),
                    Box::new(Self::Mul(a.clone(), Box::new(db))),
                )
            }
            Self::Div(a, b) => {
                let da = a.differentiate(var);
                let db = b.differentiate(var);
                let num = Self::Sub(
                    Box::new(Self::Mul(Box::new(da), b.clone())),
                    Box::new(Self::Mul(a.clone(), Box::new(db))),
                );
                let den = Self::Pow(b.clone(), Box::new(Self::Const(2.0)));
                Self::Div(Box::new(num), Box::new(den))
            }
            Self::Pow(base, exp) => {
                let base_has = base.contains_var(var);
                let exp_has = exp.contains_var(var);
                if !base_has && !exp_has {
                    Self::Const(0.0)
                } else if !exp_has {
                    let dbase = base.differentiate(var);
                    let new_exp = Self::Sub(exp.clone(), Box::new(Self::Const(1.0)));
                    Self::Mul(
                        Box::new(Self::Mul(
                            exp.clone(),
                            Box::new(Self::Pow(base.clone(), Box::new(new_exp))),
                        )),
                        Box::new(dbase),
                    )
                } else if !base_has {
                    let dexp = exp.differentiate(var);
                    let ln_base = if **base == Self::EulerE {
                        Self::Const(1.0)
                    } else {
                        Self::Func(MathFunc::Ln, base.clone())
                    };
                    Self::Mul(
                        Box::new(Self::Mul(
                            Box::new(self.clone()),
                            Box::new(ln_base),
                        )),
                        Box::new(dexp),
                    )
                } else {
                    let dbase = base.differentiate(var);
                    let dexp = exp.differentiate(var);
                    let term1 = Self::Mul(
                        Box::new(dexp),
                        Box::new(Self::Func(MathFunc::Ln, base.clone())),
                    );
                    let term2 = Self::Div(
                        Box::new(Self::Mul(exp.clone(), Box::new(dbase))),
                        base.clone(),
                    );
                    Self::Mul(
                        Box::new(self.clone()),
                        Box::new(Self::Add(Box::new(term1), Box::new(term2))),
                    )
                }
            }
            Self::Func(func, u) => {
                let du = u.differentiate(var);
                let df_du = match func {
                    MathFunc::Sin => Self::Func(MathFunc::Cos, u.clone()),
                    MathFunc::Cos => Self::Neg(Box::new(Self::Func(MathFunc::Sin, u.clone()))),
                    MathFunc::Tan => Self::Pow(
                        Box::new(Self::Func(MathFunc::Sec, u.clone())),
                        Box::new(Self::Const(2.0)),
                    ),
                    MathFunc::Sec => Self::Mul(
                        Box::new(Self::Func(MathFunc::Sec, u.clone())),
                        Box::new(Self::Func(MathFunc::Tan, u.clone())),
                    ),
                    MathFunc::Csc => Self::Neg(Box::new(Self::Mul(
                        Box::new(Self::Func(MathFunc::Csc, u.clone())),
                        Box::new(Self::Func(MathFunc::Cot, u.clone())),
                    ))),
                    MathFunc::Cot => Self::Neg(Box::new(Self::Pow(
                        Box::new(Self::Func(MathFunc::Csc, u.clone())),
                        Box::new(Self::Const(2.0)),
                    ))),
                    MathFunc::Asin => Self::Div(
                        Box::new(Self::Const(1.0)),
                        Box::new(Self::Func(
                            MathFunc::Sqrt,
                            Box::new(Self::Sub(
                                Box::new(Self::Const(1.0)),
                                Box::new(Self::Pow(u.clone(), Box::new(Self::Const(2.0)))),
                            )),
                        )),
                    ),
                    MathFunc::Acos => Self::Neg(Box::new(Self::Div(
                        Box::new(Self::Const(1.0)),
                        Box::new(Self::Func(
                            MathFunc::Sqrt,
                            Box::new(Self::Sub(
                                Box::new(Self::Const(1.0)),
                                Box::new(Self::Pow(u.clone(), Box::new(Self::Const(2.0)))),
                            )),
                        )),
                    ))),
                    MathFunc::Atan => Self::Div(
                        Box::new(Self::Const(1.0)),
                        Box::new(Self::Add(
                            Box::new(Self::Const(1.0)),
                            Box::new(Self::Pow(u.clone(), Box::new(Self::Const(2.0)))),
                        )),
                    ),
                    MathFunc::Sinh => Self::Func(MathFunc::Cosh, u.clone()),
                    MathFunc::Cosh => Self::Func(MathFunc::Sinh, u.clone()),
                    MathFunc::Tanh => Self::Sub(
                        Box::new(Self::Const(1.0)),
                        Box::new(Self::Pow(
                            Box::new(Self::Func(MathFunc::Tanh, u.clone())),
                            Box::new(Self::Const(2.0)),
                        )),
                    ),
                    MathFunc::Exp => Self::Func(MathFunc::Exp, u.clone()),
                    MathFunc::Ln => Self::Div(Box::new(Self::Const(1.0)), u.clone()),
                    MathFunc::Sqrt => Self::Div(
                        Box::new(Self::Const(1.0)),
                        Box::new(Self::Mul(
                            Box::new(Self::Const(2.0)),
                            Box::new(Self::Func(MathFunc::Sqrt, u.clone())),
                        )),
                    ),
                    MathFunc::Abs => Self::Div(
                        u.clone(),
                        Box::new(Self::Func(MathFunc::Abs, u.clone())),
                    ),
                };
                Self::Mul(Box::new(df_du), Box::new(du))
            }
        };
        raw.simplify()
    }

    pub fn simplify(&self) -> Self {
        match self {
            Self::Const(v) => {
                if v.abs() < 1e-13 {
                    Self::Const(0.0)
                } else {
                    Self::Const(*v)
                }
            }
            Self::Pi | Self::EulerE | Self::Var(_) => self.clone(),
            Self::Neg(a) => {
                let sa = a.simplify();
                match sa {
                    Self::Const(v) => {
                        if v.abs() < 1e-13 {
                            Self::Const(0.0)
                        } else {
                            Self::Const(-v)
                        }
                    }
                    Self::Neg(inner) => *inner,
                    other => Self::Neg(Box::new(other)),
                }
            }
            Self::Add(a, b) => {
                let sa = a.simplify();
                let sb = b.simplify();
                match (&sa, &sb) {
                    (Self::Const(va), Self::Const(vb)) => Self::Const(va + vb),
                    (Self::Const(va), _) if va.abs() < 1e-13 => sb,
                    (_, Self::Const(vb)) if vb.abs() < 1e-13 => sa,
                    (_, Self::Neg(inner)) => Self::Sub(Box::new(sa), inner.clone()),
                    _ => Self::Add(Box::new(sa), Box::new(sb)),
                }
            }
            Self::Sub(a, b) => {
                let sa = a.simplify();
                let sb = b.simplify();
                match (&sa, &sb) {
                    (Self::Const(va), Self::Const(vb)) => Self::Const(va - vb),
                    (_, Self::Const(vb)) if vb.abs() < 1e-13 => sa,
                    (Self::Const(va), _) if va.abs() < 1e-13 => Self::Neg(Box::new(sb)).simplify(),
                    (_, Self::Neg(inner)) => Self::Add(Box::new(sa), inner.clone()),
                    _ if sa == sb => Self::Const(0.0),
                    _ => Self::Sub(Box::new(sa), Box::new(sb)),
                }
            }
            Self::Mul(a, b) => {
                let sa = a.simplify();
                let sb = b.simplify();
                match (&sa, &sb) {
                    (Self::Const(va), _) if va.abs() < 1e-13 => Self::Const(0.0),
                    (_, Self::Const(vb)) if vb.abs() < 1e-13 => Self::Const(0.0),
                    (Self::Const(va), Self::Const(vb)) => Self::Const(va * vb),
                    (Self::Const(va), _) if (va - 1.0).abs() < 1e-13 => sb,
                    (_, Self::Const(vb)) if (vb - 1.0).abs() < 1e-13 => sa,
                    (Self::Const(va), _) if (va + 1.0).abs() < 1e-13 => {
                        Self::Neg(Box::new(sb)).simplify()
                    }
                    (_, Self::Const(vb)) if (vb + 1.0).abs() < 1e-13 => {
                        Self::Neg(Box::new(sa)).simplify()
                    }
                    _ => Self::Mul(Box::new(sa), Box::new(sb)),
                }
            }
            Self::Div(a, b) => {
                let sa = a.simplify();
                let sb = b.simplify();
                match (&sa, &sb) {
                    (Self::Const(va), _) if va.abs() < 1e-13 => Self::Const(0.0),
                    (_, Self::Const(vb)) if (vb - 1.0).abs() < 1e-13 => sa,
                    (Self::Const(va), Self::Const(vb)) if vb.abs() > 1e-12 => {
                        let q = va / vb;
                        if (q - q.round()).abs() < 1e-12 {
                            Self::Const(q.round())
                        } else {
                            Self::Div(Box::new(sa), Box::new(sb))
                        }
                    }
                    _ if sa == sb => Self::Const(1.0),
                    _ => Self::Div(Box::new(sa), Box::new(sb)),
                }
            }
            Self::Pow(base, exp) => {
                let sb = base.simplify();
                let se = exp.simplify();
                match (&sb, &se) {
                    (_, Self::Const(ve)) if ve.abs() < 1e-13 => Self::Const(1.0),
                    (_, Self::Const(ve)) if (ve - 1.0).abs() < 1e-13 => sb,
                    (Self::Const(vb), Self::Const(ve)) => {
                        let p = vb.powf(*ve);
                        if p.is_finite() && (p - p.round()).abs() < 1e-12 {
                            Self::Const(p.round())
                        } else {
                            Self::Pow(Box::new(sb), Box::new(se))
                        }
                    }
                    _ => Self::Pow(Box::new(sb), Box::new(se)),
                }
            }
            Self::Func(f, inner) => Self::Func(*f, Box::new(inner.simplify())),
        }
    }

    fn precedence(&self) -> u8 {
        match self {
            Self::Add(_, _) | Self::Sub(_, _) => 1,
            Self::Mul(_, _) | Self::Div(_, _) => 2,
            Self::Neg(_) => 3,
            Self::Pow(_, _) => 4,
            Self::Const(_) | Self::Pi | Self::EulerE | Self::Var(_) | Self::Func(_, _) => 5,
        }
    }

    pub fn to_plain_string(&self) -> String {
        match self {
            Self::Const(v) => {
                if (*v - v.round()).abs() < 1e-10 {
                    format!("{}", v.round() as i64)
                } else {
                    format!("{:.4}", v)
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            }
            Self::Pi => "pi".to_string(),
            Self::EulerE => "e".to_string(),
            Self::Var(name) => name.clone(),
            Self::Neg(a) => {
                if a.precedence() < 3 {
                    format!("-({})", a.to_plain_string())
                } else {
                    format!("-{}", a.to_plain_string())
                }
            }
            Self::Add(a, b) => format!("{} + {}", a.to_plain_string(), b.to_plain_string()),
            Self::Sub(a, b) => {
                let right = if b.precedence() <= 1 {
                    format!("({})", b.to_plain_string())
                } else {
                    b.to_plain_string()
                };
                format!("{} - {}", a.to_plain_string(), right)
            }
            Self::Mul(a, b) => {
                let left = if a.precedence() < 2 {
                    format!("({})", a.to_plain_string())
                } else {
                    a.to_plain_string()
                };
                let right = if b.precedence() < 2 {
                    format!("({})", b.to_plain_string())
                } else {
                    b.to_plain_string()
                };
                format!("{} * {}", left, right)
            }
            Self::Div(a, b) => {
                let left = if a.precedence() < 2 {
                    format!("({})", a.to_plain_string())
                } else {
                    a.to_plain_string()
                };
                let right = if b.precedence() <= 2 {
                    format!("({})", b.to_plain_string())
                } else {
                    b.to_plain_string()
                };
                format!("{} / {}", left, right)
            }
            Self::Pow(base, exp) => {
                let left = if base.precedence() <= 4 {
                    format!("({})", base.to_plain_string())
                } else {
                    base.to_plain_string()
                };
                let right = if exp.precedence() < 5 {
                    format!("({})", exp.to_plain_string())
                } else {
                    exp.to_plain_string()
                };
                format!("{}^{}", left, right)
            }
            Self::Func(f, arg) => format!("{}({})", f.name(), arg.to_plain_string()),
        }
    }

    /// Formats the AST as canonical 2D LaTeX with stacked `\frac`, `\sqrt`, `\pi`, `^{...}`, and implicit multiplication.
    pub fn to_latex(&self) -> String {
        match self {
            Self::Const(v) => {
                if (*v - v.round()).abs() < 1e-10 {
                    format!("{}", v.round() as i64)
                } else {
                    format!("{:.4}", v)
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            }
            Self::Pi => r"\pi".to_string(),
            Self::EulerE => "e".to_string(),
            Self::Var(name) => format_var_latex(name),
            Self::Neg(a) => {
                if a.precedence() < 3 {
                    format!(r"-\left({}\right)", a.to_latex())
                } else {
                    format!("-{}", a.to_latex())
                }
            }
            Self::Add(a, b) => format!("{} + {}", a.to_latex(), b.to_latex()),
            Self::Sub(a, b) => {
                let right = if b.precedence() <= 1 {
                    format!(r"\left({}\right)", b.to_latex())
                } else {
                    b.to_latex()
                };
                format!("{} - {}", a.to_latex(), right)
            }
            Self::Mul(a, b) => {
                let left_raw = a.to_latex();
                let right_raw = b.to_latex();
                let left = if a.precedence() < 2 {
                    format!(r"\left({}\right)", left_raw)
                } else {
                    left_raw
                };
                let right = if b.precedence() < 2 || matches!(b.as_ref(), Self::Neg(_)) {
                    format!(r"\left({}\right)", right_raw)
                } else {
                    right_raw
                };
                let is_const_right = matches!(b.as_ref(), Self::Const(_));
                if is_const_right {
                    format!(r"{} \cdot {}", left, right)
                } else if needs_tex_space_after(&left, &right) {
                    format!("{} {}", left, right)
                } else {
                    format!("{}{}", left, right)
                }
            }
            Self::Div(a, b) => format!(r"\frac{{{}}}{{{}}}", a.to_latex(), b.to_latex()),
            Self::Pow(base, exp) => {
                let b_str = base.to_latex();
                let need_parens = matches!(
                    base.as_ref(),
                    Self::Add(_, _)
                        | Self::Sub(_, _)
                        | Self::Mul(_, _)
                        | Self::Div(_, _)
                        | Self::Neg(_)
                        | Self::Pow(_, _)
                        | Self::Func(_, _)
                );
                let left = if need_parens {
                    format!(r"\left({}\right)", b_str)
                } else {
                    b_str
                };
                format!("{}^{{{}}}", left, exp.to_latex())
            }
            Self::Func(f, arg) => {
                let inner = arg.to_latex();
                match f {
                    MathFunc::Sqrt => format!(r"\sqrt{{{}}}", inner),
                    MathFunc::Abs => format!(r"\left|{}\right|", inner),
                    MathFunc::Exp => {
                        if inner.contains(r"\frac") {
                            format!(r"\exp\left({}\right)", inner)
                        } else {
                            format!(r"e^{{{}}}", inner)
                        }
                    }
                    MathFunc::Ln => format!(r"\ln\left({}\right)", inner),
                    MathFunc::Asin => format!(r"\arcsin\left({}\right)", inner),
                    MathFunc::Acos => format!(r"\arccos\left({}\right)", inner),
                    MathFunc::Atan => format!(r"\arctan\left({}\right)", inner),
                    _ => format!(r"\{}\left({}\right)", f.name(), inner),
                }
            }
        }
    }
}

fn needs_tex_space_after(left: &str, right: &str) -> bool {
    let first_r = right.chars().next();
    if !matches!(first_r, Some(c) if c.is_ascii_alphanumeric()) {
        return false;
    }
    if let Some(bs) = left.rfind('\\') {
        let tail = &left[bs + 1..];
        !tail.is_empty() && tail.chars().all(|c| c.is_ascii_alphabetic())
    } else {
        false
    }
}

fn format_var_latex(name: &str) -> String {
    match name {
        "pi" => return r"\pi".to_string(),
        "theta" => return r"\theta".to_string(),
        "lambda" => return r"\lambda".to_string(),
        "omega" => return r"\omega".to_string(),
        "alpha" => return r"\alpha".to_string(),
        "beta" => return r"\beta".to_string(),
        "gamma" => return r"\gamma".to_string(),
        "delta" => return r"\delta".to_string(),
        "eps" | "epsilon" => return r"\varepsilon".to_string(),
        "mu" => return r"\mu".to_string(),
        "sigma" => return r"\sigma".to_string(),
        "phi" => return r"\phi".to_string(),
        "Delta" => return r"\Delta".to_string(),
        "Theta" => return r"\Theta".to_string(),
        "x_bar" => return r"\bar{x}".to_string(),
        "y_bar" => return r"\bar{y}".to_string(),
        "y_hat" => return r"\hat{y}".to_string(),
        "theta_hat" => return r"\hat{\theta}".to_string(),
        "lambda_hat" => return r"\hat{\lambda}".to_string(),
        "x_hat" => return r"\hat{x}".to_string(),
        _ => {}
    }
    if let Some((stem, sub)) = name.split_once('_') {
        let s_tex = format_var_latex(stem);
        let sub_tex = format_var_latex(sub);
        return format!("{}_{{{}}}", s_tex, sub_tex);
    }
    name.to_string()
}

pub fn plain_input_to_latex(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty input".to_string());
    }
    if (trimmed.starts_with('<') || trimmed.starts_with('[')) && trimmed.contains(',') {
        let (p, q) = parse_vector2(trimmed)?;
        return Ok(format!(
            r"\left\langle {},\, {} \right\rangle",
            p.to_latex(),
            q.to_latex()
        ));
    }
    let ast = Expr::parse(trimmed)?;
    Ok(ast.to_latex())
}

pub fn parse_vector2(input: &str) -> Result<(Expr, Expr), String> {
    let trimmed = input.trim();
    let inner = trimmed
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .or_else(|| trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')))
        .or_else(|| trimmed.strip_prefix('(').and_then(|s| s.strip_suffix(')')))
        .unwrap_or(trimmed);

    let mut depth = 0i32;
    let mut split_at = None;
    for (idx, ch) in inner.char_indices() {
        match ch {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            ',' if depth == 0 => {
                if split_at.is_some() {
                    return Err("Expected exactly 2 vector components <P, Q>.".to_string());
                }
                split_at = Some(idx);
            }
            _ => {}
        }
    }

    let comma_idx = split_at
        .ok_or_else(|| "Enter two comma-separated components, e.g. <2*x, 3*y>.".to_string())?;
    let left_str = inner[..comma_idx].trim();
    let right_str = inner[comma_idx + 1..].trim();
    Ok((Expr::parse(left_str)?, Expr::parse(right_str)?))
}

pub fn check_numeric_equivalence(user_input: &str, expected: f64, tol: f64) -> Result<bool, String> {
    let expr = Expr::parse(user_input)?;
    let env = EvalEnv::new();
    let val = expr.eval(&env);
    if !val.is_finite() {
        return Err("Expression must evaluate to a finite constant number (no free variables).".to_string());
    }
    let scale = 1.0_f64.max(expected.abs());
    Ok((val - expected).abs() <= tol * scale)
}

pub fn check_scalar_equivalence(
    user_input: &str,
    expected_expr_str: &str,
    vars: &[&str],
) -> Result<bool, String> {
    let user_expr = Expr::parse(user_input)?;
    let expected_expr = Expr::parse(expected_expr_str)?;
    compare_ast_on_grid(&user_expr, &expected_expr, vars)
}

pub fn check_vector2_equivalence(
    user_input: &str,
    expected_p: &str,
    expected_q: &str,
    vars: &[&str],
) -> Result<bool, String> {
    let (up, uq) = parse_vector2(user_input)?;
    let ep = Expr::parse(expected_p)?;
    let eq = Expr::parse(expected_q)?;
    let ok_p = compare_ast_on_grid(&up, &ep, vars)?;
    let ok_q = compare_ast_on_grid(&uq, &eq, vars)?;
    Ok(ok_p && ok_q)
}

fn compare_ast_on_grid(user: &Expr, expected: &Expr, vars: &[&str]) -> Result<bool, String> {
    let sample_bank: &[f64] = &[
        -2.37, -1.61, -0.83, -0.41, 0.23, 0.47, 0.79, 1.19, 1.67, 2.29, 2.83,
    ];
    let mut valid_samples = 0usize;

    for (idx, &base) in sample_bank.iter().enumerate() {
        let mut env = EvalEnv::new();
        for (v_idx, &vname) in vars.iter().enumerate() {
            let shifted = base + 0.17 * (v_idx as f64) + 0.03 * ((idx % 3) as f64);
            // Also include positive interior points for logs/radicals
            let val = if idx >= 4 { shifted.abs() + 0.19 } else { shifted };
            env.insert(vname.to_string(), val);
        }

        let ev = expected.eval(&env);
        if !ev.is_finite() || ev.abs() > 1e8 {
            continue;
        }
        let uv = user.eval(&env);
        if !uv.is_finite() {
            return Ok(false);
        }
        valid_samples += 1;
        let tol = 1e-4 * (1.0_f64.max(ev.abs()));
        if (uv - ev).abs() > tol {
            return Ok(false);
        }
    }

    if valid_samples < 3 {
        // Fallback probe on (0.35, 0.85) inside (-1, 1) for inverse trig / unit-disk domains
        for &pt in &[0.18, 0.37, 0.56, 0.74] {
            let mut env = EvalEnv::new();
            for (v_idx, &vname) in vars.iter().enumerate() {
                env.insert(vname.to_string(), pt + 0.05 * (v_idx as f64));
            }
            let ev = expected.eval(&env);
            if ev.is_finite() {
                let uv = user.eval(&env);
                if !uv.is_finite() || (uv - ev).abs() > 1e-4 * (1.0_f64.max(ev.abs())) {
                    return Ok(false);
                }
                valid_samples += 1;
            }
        }
    }

    Ok(valid_samples >= 2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiemannMethod {
    Left,
    Right,
    Midpoint,
    Trapezoid,
    LowerDarboux,
    UpperDarboux,
}

impl RiemannMethod {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Left => "Left Endpoint",
            Self::Right => "Right Endpoint",
            Self::Midpoint => "Midpoint Rule",
            Self::Trapezoid => "Trapezoidal Rule",
            Self::LowerDarboux => "Lower Darboux Sum L(f, P)",
            Self::UpperDarboux => "Upper Darboux Sum U(f, P)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RiemannSummary {
    pub estimate: f64,
    pub exact_simpson: f64,
    pub abs_error: f64,
    /// Each tuple is (x_left, x_right, y_left_top, y_right_top)
    pub subintervals: Vec<(f64, f64, f64, f64)>,
}

pub fn riemann_sum(
    expr: &Expr,
    var: &str,
    a: f64,
    b: f64,
    n: usize,
    method: RiemannMethod,
) -> RiemannSummary {
    let steps = n.max(1);
    let dx = (b - a) / (steps as f64);
    let mut sum = 0.0;
    let mut subintervals = Vec::with_capacity(steps);

    for i in 0..steps {
        let xl = a + (i as f64) * dx;
        let xr = xl + dx;
        let xm = 0.5 * (xl + xr);
        let yl = expr.eval_1d(var, xl);
        let yr = expr.eval_1d(var, xr);
        let ym = expr.eval_1d(var, xm);

        let (h_left, h_right, contrib) = match method {
            RiemannMethod::Left => (yl, yl, yl * dx),
            RiemannMethod::Right => (yr, yr, yr * dx),
            RiemannMethod::Midpoint => (ym, ym, ym * dx),
            RiemannMethod::Trapezoid => (yl, yr, 0.5 * (yl + yr) * dx),
            RiemannMethod::LowerDarboux => {
                let mut inf = yl.min(yr).min(ym);
                for k in 1..8 {
                    let xk = xl + (k as f64 / 8.0) * dx;
                    let yk = expr.eval_1d(var, xk);
                    if yk.is_finite() {
                        inf = inf.min(yk);
                    }
                }
                (inf, inf, inf * dx)
            }
            RiemannMethod::UpperDarboux => {
                let mut sup = yl.max(yr).max(ym);
                for k in 1..8 {
                    let xk = xl + (k as f64 / 8.0) * dx;
                    let yk = expr.eval_1d(var, xk);
                    if yk.is_finite() {
                        sup = sup.max(yk);
                    }
                }
                (sup, sup, sup * dx)
            }
        };

        if contrib.is_finite() {
            sum += contrib;
            subintervals.push((xl, xr, h_left, h_right));
        }
    }

    let exact = adaptive_simpson(expr, var, a, b, 1e-8, 12);
    RiemannSummary {
        estimate: sum,
        exact_simpson: exact,
        abs_error: (sum - exact).abs(),
        subintervals,
    }
}

pub fn adaptive_simpson(
    expr: &Expr,
    var: &str,
    a: f64,
    b: f64,
    eps: f64,
    max_depth: u32,
) -> f64 {
    fn simpson_step(expr: &Expr, var: &str, a: f64, b: f64) -> (f64, f64, f64, f64, f64) {
        let c = 0.5 * (a + b);
        let fa = expr.eval_1d(var, a);
        let fb = expr.eval_1d(var, b);
        let fc = expr.eval_1d(var, c);
        let s = ((b - a) / 6.0) * (fa + 4.0 * fc + fb);
        (c, fa, fb, fc, s)
    }

    fn recurse(
        expr: &Expr,
        var: &str,
        a: f64,
        b: f64,
        eps: f64,
        whole: f64,
        fa: f64,
        fb: f64,
        fc: f64,
        depth: u32,
    ) -> f64 {
        let c = 0.5 * (a + b);
        let d = 0.5 * (a + c);
        let e = 0.5 * (c + b);
        let fd = expr.eval_1d(var, d);
        let fe = expr.eval_1d(var, e);
        if !fd.is_finite() || !fe.is_finite() {
            return f64::NAN;
        }
        let left = ((c - a) / 6.0) * (fa + 4.0 * fd + fc);
        let right = ((b - c) / 6.0) * (fc + 4.0 * fe + fb);
        if !left.is_finite() || !right.is_finite() {
            return f64::NAN;
        }
        if depth == 0 || (left + right - whole).abs() <= 15.0 * eps {
            left + right + (left + right - whole) / 15.0
        } else {
            recurse(expr, var, a, c, 0.5 * eps, left, fa, fc, fd, depth - 1)
                + recurse(expr, var, c, b, 0.5 * eps, right, fc, fb, fe, depth - 1)
        }
    }

    if !a.is_finite() || !b.is_finite() || !eps.is_finite() || eps <= 0.0 {
        return f64::NAN;
    }
    if (b - a).abs() == 0.0 {
        return if expr.eval_1d(var, a).is_finite() {
            0.0
        } else {
            f64::NAN
        };
    }

    let (_, fa, fb, fc, whole) = simpson_step(expr, var, a, b);
    if !fa.is_finite() || !fb.is_finite() || !fc.is_finite() || !whole.is_finite() {
        return f64::NAN;
    }
    recurse(expr, var, a, b, eps, whole, fa, fb, fc, max_depth)
}

/// Evaluates composite Simpson's 1/3 rule over `[a, b]` using `n_subintervals` (rounded up to even >= 2).
pub fn composite_simpson(expr: &Expr, var: &str, a: f64, b: f64, n_subintervals: usize) -> f64 {
    if !a.is_finite() || !b.is_finite() {
        return f64::NAN;
    }
    let n = n_subintervals.max(2);
    let n_even = if n % 2 == 0 { n } else { n + 1 };
    let h = (b - a) / (n_even as f64);
    let mut sum = expr.eval_1d(var, a) + expr.eval_1d(var, b);
    for i in 1..n_even {
        let x = a + (i as f64) * h;
        let weight = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += weight * expr.eval_1d(var, x);
    }
    (h / 3.0) * sum
}

/// Evaluates Gauss-Legendre quadrature on `[a, b]` using `order` nodes (`2`, `4`, or `8`) across `panels` subintervals.
/// Single-panel Gauss-Legendre of order `m` integrates polynomials of degree `<= 2m - 1` exactly.
pub fn gauss_legendre_integrate(
    expr: &Expr,
    var: &str,
    a: f64,
    b: f64,
    order: usize,
    panels: usize,
) -> f64 {
    if !a.is_finite() || !b.is_finite() {
        return f64::NAN;
    }
    const GL2_NODES: [f64; 2] = [-0.577_350_269_189_625_7, 0.577_350_269_189_625_7];
    const GL2_WEIGHTS: [f64; 2] = [1.0, 1.0];

    const GL4_NODES: [f64; 4] = [
        -0.861_136_311_594_052_6,
        -0.339_981_043_584_856_26,
        0.339_981_043_584_856_26,
        0.861_136_311_594_052_6,
    ];
    const GL4_WEIGHTS: [f64; 4] = [
        0.347_854_845_137_453_85,
        0.652_145_154_862_546_1,
        0.652_145_154_862_546_1,
        0.347_854_845_137_453_85,
    ];

    const GL8_NODES: [f64; 8] = [
        -0.960_289_856_497_536_3,
        -0.796_666_477_413_626_7,
        -0.525_532_409_916_329,
        -0.183_434_642_495_649_8,
        0.183_434_642_495_649_8,
        0.525_532_409_916_329,
        0.796_666_477_413_626_7,
        0.960_289_856_497_536_3,
    ];
    const GL8_WEIGHTS: [f64; 8] = [
        0.101_228_536_290_376_26,
        0.222_381_034_453_374_47,
        0.313_706_645_877_887_3,
        0.362_683_783_378_362,
        0.362_683_783_378_362,
        0.313_706_645_877_887_3,
        0.222_381_034_453_374_47,
        0.101_228_536_290_376_26,
    ];

    let (nodes, weights): (&[f64], &[f64]) = match order {
        0..=2 => (&GL2_NODES, &GL2_WEIGHTS),
        3..=4 => (&GL4_NODES, &GL4_WEIGHTS),
        _ => (&GL8_NODES, &GL8_WEIGHTS),
    };

    let p = panels.max(1);
    let h = (b - a) / (p as f64);
    let mut total = 0.0_f64;
    for idx in 0..p {
        let xl = a + (idx as f64) * h;
        let xr = xl + h;
        let mid = 0.5 * (xl + xr);
        let half = 0.5 * (xr - xl);
        let mut panel_sum = 0.0_f64;
        for (&xi, &wi) in nodes.iter().zip(weights.iter()) {
            let v = expr.eval_1d(var, mid + half * xi);
            if !v.is_finite() {
                return f64::NAN;
            }
            panel_sum += wi * v;
        }
        total += half * panel_sum;
    }
    total
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuadratureMethodKind {
    LeftRiemann,
    Midpoint,
    Trapezoid,
    CompositeSimpson,
    GaussLegendre2,
    GaussLegendre4,
    GaussLegendre8,
}

impl QuadratureMethodKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::LeftRiemann => "Left Riemann",
            Self::Midpoint => "Midpoint",
            Self::Trapezoid => "Trapezoid",
            Self::CompositeSimpson => "Composite Simpson",
            Self::GaussLegendre2 => "Gauss-Legendre 2-pt",
            Self::GaussLegendre4 => "Gauss-Legendre 4-pt",
            Self::GaussLegendre8 => "Gauss-Legendre 8-pt",
        }
    }

    pub fn theoretical_order(self) -> u8 {
        match self {
            Self::LeftRiemann => 1,
            Self::Midpoint | Self::Trapezoid => 2,
            Self::CompositeSimpson | Self::GaussLegendre2 => 4,
            Self::GaussLegendre4 => 8,
            Self::GaussLegendre8 => 16,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuadratureRow {
    pub method: String,
    pub theoretical_order: u8,
    pub panels: usize,
    pub func_evals: usize,
    pub estimate: f64,
    pub abs_error: f64,
    pub empirical_order: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuadratureBenchmarkReport {
    pub schema_version: String,
    pub expression_label: String,
    pub a: f64,
    pub b: f64,
    pub reference_value: f64,
    pub mean_order_left: f64,
    pub mean_order_midpoint: f64,
    pub mean_order_trapezoid: f64,
    pub mean_order_simpson: f64,
    pub gl8_single_panel_error: f64,
    pub rows: Vec<QuadratureRow>,
}

impl QuadratureBenchmarkReport {
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn to_csv(&self) -> String {
        let mut out = String::from(
            "expression_label,a,b,reference_value,method,theoretical_order,panels,func_evals,estimate,abs_error,empirical_order\n",
        );
        let label_esc = format!("\"{}\"", self.expression_label.replace('"', "\"\""));
        for r in &self.rows {
            let ord = r
                .empirical_order
                .map(|o| format!("{o:.6}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "{},{:.6},{:.6},{:.12},{},{},{},{},{:.12},{:.10e},{}\n",
                label_esc,
                self.a,
                self.b,
                self.reference_value,
                r.method,
                r.theoretical_order,
                r.panels,
                r.func_evals,
                r.estimate,
                r.abs_error,
                ord,
            ));
        }
        out
    }
}

/// Benchmarks panel-doubling quadrature convergence across Left Riemann (`O(h)`), Midpoint/Trapezoid (`O(h^2)`),
/// Composite Simpson (`O(h^4)`), and Gauss-Legendre 2/4/8-point rules against an adaptive Simpson reference.
pub fn benchmark_quadrature_convergence(
    expr: &Expr,
    var: &str,
    expr_label: &str,
    a: f64,
    b: f64,
) -> QuadratureBenchmarkReport {
    let ref_val = adaptive_simpson(expr, var, a, b, 1e-13, 18);
    let composite_panels = [4_usize, 8, 16, 32, 64];
    let gl_panels = [1_usize, 2, 4, 8];

    let mut rows = Vec::new();

    let mut run_method = |kind: QuadratureMethodKind, panels_list: &[usize]| -> f64 {
        let mut prev_err: Option<f64> = None;
        let mut orders = Vec::new();
        for &n in panels_list {
            let (est, evals) = match kind {
                QuadratureMethodKind::LeftRiemann => {
                    let s = riemann_sum(expr, var, a, b, n, RiemannMethod::Left);
                    (s.estimate, n)
                }
                QuadratureMethodKind::Midpoint => {
                    let s = riemann_sum(expr, var, a, b, n, RiemannMethod::Midpoint);
                    (s.estimate, n)
                }
                QuadratureMethodKind::Trapezoid => {
                    let s = riemann_sum(expr, var, a, b, n, RiemannMethod::Trapezoid);
                    (s.estimate, n + 1)
                }
                QuadratureMethodKind::CompositeSimpson => {
                    (composite_simpson(expr, var, a, b, n), n + 1)
                }
                QuadratureMethodKind::GaussLegendre2 => {
                    (gauss_legendre_integrate(expr, var, a, b, 2, n), 2 * n)
                }
                QuadratureMethodKind::GaussLegendre4 => {
                    (gauss_legendre_integrate(expr, var, a, b, 4, n), 4 * n)
                }
                QuadratureMethodKind::GaussLegendre8 => {
                    (gauss_legendre_integrate(expr, var, a, b, 8, n), 8 * n)
                }
            };
            let err = (est - ref_val).abs();
            let emp_order = if let Some(pe) = prev_err {
                if pe > 1e-13 && err > 1e-13 {
                    let o = (pe / err).log2();
                    if o.is_finite() {
                        orders.push(o);
                        Some(o)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };
            prev_err = Some(err);
            rows.push(QuadratureRow {
                method: kind.label().to_string(),
                theoretical_order: kind.theoretical_order(),
                panels: n,
                func_evals: evals,
                estimate: est,
                abs_error: err,
                empirical_order: emp_order,
            });
        }
        if orders.is_empty() {
            0.0
        } else {
            orders.iter().sum::<f64>() / (orders.len() as f64)
        }
    };

    let mean_order_left = run_method(QuadratureMethodKind::LeftRiemann, &composite_panels);
    let mean_order_midpoint = run_method(QuadratureMethodKind::Midpoint, &composite_panels);
    let mean_order_trapezoid = run_method(QuadratureMethodKind::Trapezoid, &composite_panels);
    let mean_order_simpson = run_method(QuadratureMethodKind::CompositeSimpson, &composite_panels);
    let _ = run_method(QuadratureMethodKind::GaussLegendre2, &gl_panels);
    let _ = run_method(QuadratureMethodKind::GaussLegendre4, &gl_panels);
    let _ = run_method(QuadratureMethodKind::GaussLegendre8, &gl_panels);

    let gl8_single_panel_error = (gauss_legendre_integrate(expr, var, a, b, 8, 1) - ref_val).abs();

    QuadratureBenchmarkReport {
        schema_version: "calclab_quadrature_benchmark_v1".to_string(),
        expression_label: expr_label.to_string(),
        a,
        b,
        reference_value: ref_val,
        mean_order_left,
        mean_order_midpoint,
        mean_order_trapezoid,
        mean_order_simpson,
        gl8_single_panel_error,
        rows,
    }
}

/// Computes Taylor polynomial coefficients c_k = f^(k)(center) / k! for k = 0..=degree
pub fn taylor_polynomial_at(
    expr: &Expr,
    var: &str,
    center: f64,
    degree: usize,
) -> (Vec<f64>, String) {
    let mut coeffs = Vec::with_capacity(degree + 1);
    let mut deriv = expr.simplify();
    let mut factorial = 1.0_f64;
    let mut terms = Vec::new();

    for k in 0..=degree {
        if k > 0 {
            factorial *= k as f64;
            deriv = deriv.differentiate(var);
        }
        let val = deriv.eval_1d(var, center);
        let ck = if val.is_finite() { val / factorial } else { 0.0 };
        coeffs.push(ck);

        if ck.abs() > 1e-8 {
            let base_str = if center.abs() < 1e-9 {
                var.to_string()
            } else if center > 0.0 {
                format!("({} - {:.2})", var, center)
            } else {
                format!("({} + {:.2})", var, -center)
            };
            let term = match k {
                0 => format!("{:.4}", ck),
                1 => format!("{:.4}*{}", ck, base_str),
                _ => format!("{:.4}*{}^{}", ck, base_str, k),
            };
            terms.push(term);
        }
    }

    let summary = if terms.is_empty() {
        "0".to_string()
    } else {
        terms.join(" + ").replace("+ -", "- ")
    };
    (coeffs, summary)
}

#[derive(Debug, Clone)]
pub struct FieldDiagnostics2D {
    pub f_val: f64,
    pub grad: (f64, f64),
    pub grad_norm: f64,
    pub hessian: [[f64; 2]; 2],
    pub hessian_det: f64,
    pub classification: &'static str,
    pub divergence: f64,
    pub curl_z: f64,
}

pub fn evaluate_field_2d(
    scalar_f: &Expr,
    vec_p: &Expr,
    vec_q: &Expr,
    x: f64,
    y: f64,
) -> FieldDiagnostics2D {
    let fx = scalar_f.differentiate("x");
    let fy = scalar_f.differentiate("y");
    let fxx = fx.differentiate("x");
    let fxy = fx.differentiate("y");
    let fyy = fy.differentiate("y");

    let px = vec_p.differentiate("x");
    let py = vec_p.differentiate("y");
    let qx = vec_q.differentiate("x");
    let qy = vec_q.differentiate("y");

    let f_val = scalar_f.eval_2d(x, y);
    let gx = fx.eval_2d(x, y);
    let gy = fy.eval_2d(x, y);
    let grad_norm = (gx * gx + gy * gy).sqrt();

    let h00 = fxx.eval_2d(x, y);
    let h01 = fxy.eval_2d(x, y);
    let h11 = fyy.eval_2d(x, y);
    let det = h00 * h11 - h01 * h01;

    let classification = if grad_norm > 0.15 {
        "Non-stationary slope (gradient nonzero)"
    } else if det > 1e-5 && h00 > 0.0 {
        "Local Minimum (D > 0, f_xx > 0)"
    } else if det > 1e-5 && h00 < 0.0 {
        "Local Maximum (D > 0, f_xx < 0)"
    } else if det < -1e-5 {
        "Saddle Point (D < 0)"
    } else {
        "Degenerate / Flat Critical Region (D ~ 0)"
    };

    let divergence = px.eval_2d(x, y) + qy.eval_2d(x, y);
    let curl_z = qx.eval_2d(x, y) - py.eval_2d(x, y);

    FieldDiagnostics2D {
        f_val,
        grad: (gx, gy),
        grad_norm,
        hessian: [[h00, h01], [h01, h11]],
        hessian_det: det,
        classification,
        divergence,
        curl_z,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RootMethodKind {
    Bisection,
    Secant,
    NewtonRaphson,
    Brent,
}

impl RootMethodKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bisection => "Bisection",
            Self::Secant => "Secant",
            Self::NewtonRaphson => "Newton-Raphson",
            Self::Brent => "Brent (Dekker-Brent)",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RootBenchmarkRow {
    pub method: String,
    pub converged: bool,
    pub iterations: usize,
    pub func_evals: usize,
    pub root_estimate: f64,
    pub abs_residual_fx: f64,
    pub abs_error_vs_ref: f64,
    pub empirical_order_p: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RootBenchmarkReport {
    pub schema: String,
    pub preset: String,
    pub equation_label: String,
    pub bracket_a: f64,
    pub bracket_b: f64,
    pub reference_root: f64,
    pub tolerance: f64,
    pub rows: Vec<RootBenchmarkRow>,
}

impl RootBenchmarkReport {
    pub fn to_csv(&self) -> String {
        let mut out = String::from(
            "preset,method,converged,iterations,func_evals,root_estimate,abs_residual_fx,abs_error_vs_ref,empirical_order_p\n",
        );
        for r in &self.rows {
            let ord = r
                .empirical_order_p
                .map(|p| format!("{p:.4}"))
                .unwrap_or_else(|| "NA".to_string());
            out.push_str(&format!(
                "{},{},{},{},{},{:.15},{:.6e},{:.6e},{}\n",
                self.preset,
                r.method,
                r.converged,
                r.iterations,
                r.func_evals,
                r.root_estimate,
                r.abs_residual_fx,
                r.abs_error_vs_ref,
                ord
            ));
        }
        out
    }
}

fn estimate_empirical_order(errors: &[f64]) -> Option<f64> {
    let valid: Vec<f64> = errors
        .iter()
        .copied()
        .filter(|&e| e.is_finite() && e > 1e-13 && e < 1.0)
        .collect();
    if valid.len() < 3 {
        return None;
    }
    let n = valid.len();
    let e_prev2 = valid[n - 3];
    let e_prev1 = valid[n - 2];
    let e_curr = valid[n - 1];
    let denom = (e_prev1 / e_prev2).abs().ln();
    if denom.abs() < 1e-9 {
        return None;
    }
    let num = (e_curr / e_prev1).abs().ln();
    let p = num / denom;
    if p.is_finite() && p > 0.2 && p < 4.5 {
        Some(p)
    } else {
        None
    }
}

/// Benchmarks Bisection, Secant, Newton-Raphson, and Brent's method on a canonical
/// nonlinear root-finding preset (`cos`, `cubic`, `exp`, or `kepler`), measuring
/// iterations, function evaluations, residual `|f(r)|`, and empirical convergence order `p`.
pub fn benchmark_root_finding(preset: &str, tol: f64) -> Option<RootBenchmarkReport> {
    let tol = tol.clamp(1e-14, 1e-4);
    let key = preset.trim().to_ascii_lowercase();
    let (canonical, label, expr_str, a0, b0) = match key.as_str() {
        "cos" | "dottie" => ("cos", "cos(x) - x = 0", "cos(x) - x", 0.0_f64, 1.0_f64),
        "cubic" | "wallis" => ("cubic", "x^3 - 2*x - 5 = 0", "x^3 - 2*x - 5", 2.0_f64, 3.0_f64),
        "exp" | "transcendental" => ("exp", "exp(x) - 3*x = 0", "exp(x) - 3*x", 0.0_f64, 1.0_f64),
        "kepler" | "orbit" => (
            "kepler",
            "x - 0.5*sin(x) - 1 = 0",
            "x - 0.5*sin(x) - 1",
            0.0_f64,
            3.0_f64,
        ),
        _ => return None,
    };

    let expr = Expr::parse(expr_str).ok()?;
    let deriv = expr.differentiate("x").simplify();
    let f = |x: f64| expr.eval_1d("x", x);
    let df = |x: f64| deriv.eval_1d("x", x);

    // High-precision reference root via 80 bisection steps + 6 Newton polish steps
    let mut ra = a0;
    let mut rb = b0;
    let mut fra = f(ra);
    for _ in 0..80 {
        let mid = 0.5 * (ra + rb);
        let fm = f(mid);
        if fra * fm <= 0.0 {
            rb = mid;
        } else {
            ra = mid;
            fra = fm;
        }
    }
    let mut r_ref = 0.5 * (ra + rb);
    for _ in 0..6 {
        let d = df(r_ref);
        if d.abs() > 1e-14 {
            r_ref -= f(r_ref) / d;
        }
    }

    let max_iter = 100usize;
    let mut rows = Vec::with_capacity(4);

    // 1. Bisection
    {
        let mut a = a0;
        let mut b = b0;
        let mut fa = f(a);
        let mut evals = 2usize;
        let mut iters = 0usize;
        let mut errs = Vec::new();
        let mut x = 0.5 * (a + b);
        let mut converged = false;
        for k in 1..=max_iter {
            iters = k;
            x = 0.5 * (a + b);
            let fx = f(x);
            evals += 1;
            errs.push((x - r_ref).abs());
            if fx.abs() <= tol || 0.5 * (b - a) <= tol {
                converged = true;
                break;
            }
            if fa * fx <= 0.0 {
                b = x;
            } else {
                a = x;
                fa = fx;
            }
        }
        rows.push(RootBenchmarkRow {
            method: RootMethodKind::Bisection.label().to_string(),
            converged,
            iterations: iters,
            func_evals: evals,
            root_estimate: x,
            abs_residual_fx: f(x).abs(),
            abs_error_vs_ref: (x - r_ref).abs(),
            empirical_order_p: estimate_empirical_order(&errs),
        });
    }

    // 2. Secant
    {
        let mut x0 = a0;
        let mut x1 = b0;
        let mut f0 = f(x0);
        let mut f1 = f(x1);
        let mut evals = 2usize;
        let mut iters = 0usize;
        let mut errs = Vec::new();
        let mut converged = false;
        for k in 1..=max_iter {
            iters = k;
            let denom = f1 - f0;
            if denom.abs() < 1e-16 {
                break;
            }
            let x2 = x1 - f1 * (x1 - x0) / denom;
            let f2 = f(x2);
            evals += 1;
            errs.push((x2 - r_ref).abs());
            x0 = x1;
            f0 = f1;
            x1 = x2;
            f1 = f2;
            if f1.abs() <= tol || (x1 - x0).abs() <= tol {
                converged = true;
                break;
            }
        }
        rows.push(RootBenchmarkRow {
            method: RootMethodKind::Secant.label().to_string(),
            converged,
            iterations: iters,
            func_evals: evals,
            root_estimate: x1,
            abs_residual_fx: f(x1).abs(),
            abs_error_vs_ref: (x1 - r_ref).abs(),
            empirical_order_p: estimate_empirical_order(&errs),
        });
    }

    // 3. Newton-Raphson (using symbolic derivative from Expr::diff)
    {
        let mut x = 0.5 * (a0 + b0);
        let mut evals = 0usize;
        let mut iters = 0usize;
        let mut errs = Vec::new();
        let mut converged = false;
        for k in 1..=max_iter {
            iters = k;
            let fx = f(x);
            let dfx = df(x);
            evals += 2;
            if dfx.abs() < 1e-15 {
                break;
            }
            let x_next = x - fx / dfx;
            let step = (x_next - x).abs();
            x = x_next;
            errs.push((x - r_ref).abs());
            if f(x).abs() <= tol || step <= tol {
                converged = true;
                break;
            }
        }
        rows.push(RootBenchmarkRow {
            method: RootMethodKind::NewtonRaphson.label().to_string(),
            converged,
            iterations: iters,
            func_evals: evals,
            root_estimate: x,
            abs_residual_fx: f(x).abs(),
            abs_error_vs_ref: (x - r_ref).abs(),
            empirical_order_p: estimate_empirical_order(&errs),
        });
    }

    // 4. Brent's method (inverse quadratic interpolation + secant + bisection safeguard)
    {
        let mut a = a0;
        let mut b = b0;
        let mut fa = f(a);
        let mut fb = f(b);
        let mut evals = 2usize;
        let mut c = a;
        let mut fc = fa;
        let mut d = b - a;
        let mut e = d;
        let mut iters = 0usize;
        let mut errs = Vec::new();
        let mut converged = false;

        for k in 1..=max_iter {
            iters = k;
            if (fb > 0.0 && fc > 0.0) || (fb < 0.0 && fc < 0.0) {
                c = a;
                fc = fa;
                d = b - a;
                e = d;
            }
            if fc.abs() < fb.abs() {
                a = b;
                b = c;
                c = a;
                fa = fb;
                fb = fc;
                fc = fa;
            }
            let tol1 = 2.0 * f64::EPSILON * b.abs() + 0.5 * tol;
            let xm = 0.5 * (c - b);
            errs.push((b - r_ref).abs());
            if xm.abs() <= tol1 || fb.abs() <= tol {
                converged = true;
                break;
            }
            if e.abs() >= tol1 && fa.abs() > fb.abs() {
                let s = fb / fa;
                let (mut p, mut q) = if (a - c).abs() < 1e-15 {
                    (2.0 * xm * s, 1.0 - s)
                } else {
                    let q1 = fa / fc;
                    let r1 = fb / fc;
                    (
                        s * (2.0 * xm * q1 * (q1 - r1) - (b - a) * (r1 - 1.0)),
                        (q1 - 1.0) * (r1 - 1.0) * (s - 1.0),
                    )
                };
                if p > 0.0 {
                    q = -q;
                }
                p = p.abs();
                let cond1 = 2.0 * p < (3.0 * xm * q - (tol1 * q).abs()).min((e * q).abs());
                if cond1 {
                    e = d;
                    d = p / q;
                } else {
                    d = xm;
                    e = d;
                }
            } else {
                d = xm;
                e = d;
            }
            a = b;
            fa = fb;
            if d.abs() > tol1 {
                b += d;
            } else {
                b += if xm >= 0.0 { tol1 } else { -tol1 };
            }
            fb = f(b);
            evals += 1;
        }
        rows.push(RootBenchmarkRow {
            method: RootMethodKind::Brent.label().to_string(),
            converged,
            iterations: iters,
            func_evals: evals,
            root_estimate: b,
            abs_residual_fx: f(b).abs(),
            abs_error_vs_ref: (b - r_ref).abs(),
            empirical_order_p: estimate_empirical_order(&errs),
        });
    }

    Some(RootBenchmarkReport {
        schema: "calclab_root_benchmark_v1".to_string(),
        preset: canonical.to_string(),
        equation_label: label.to_string(),
        bracket_a: a0,
        bracket_b: b0,
        reference_root: r_ref,
        tolerance: tol,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_vars_identifies_unbound_identifiers() {
        let e1 = Expr::parse("2*sin(x) + cos(pi*x) - exp(-x)").expect("parse valid x expr");
        assert!(e1.unknown_vars(&["x"]).is_empty());

        let e2 = Expr::parse("sin(t) + y*x + z").expect("parse multi-var expr");
        assert_eq!(e2.unknown_vars(&["x"]), vec!["t", "y", "z"]);
        assert_eq!(e2.unknown_vars(&["x", "y"]), vec!["t", "z"]);
    }

    #[test]
    fn scientific_exponent_literals_lex_without_breaking_euler_e() {
        let env = EvalEnv::new();
        let v_neg = Expr::parse("1e-5")
            .expect("parse 1e-5")
            .eval(&env);
        assert!((v_neg - 1e-5).abs() < 1e-15, "got {v_neg}");

        let v_pos = Expr::parse("1.5e2")
            .expect("parse 1.5e2")
            .eval(&env);
        assert!((v_pos - 150.0).abs() < 1e-12, "got {v_pos}");

        let v_upper = Expr::parse("2.5E+3")
            .expect("parse 2.5E+3")
            .eval(&env);
        assert!((v_upper - 2500.0).abs() < 1e-12, "got {v_upper}");

        let v_euler = Expr::parse("2*e")
            .expect("parse 2*e")
            .eval(&env);
        assert!((v_euler - 2.0 * std::f64::consts::E).abs() < 1e-12, "got {v_euler}");

        let v_exp_x = Expr::parse("e^x")
            .expect("parse e^x")
            .eval_1d("x", 1.0);
        assert!((v_exp_x - std::f64::consts::E).abs() < 1e-12, "got {v_exp_x}");

        let v_e_minus_1 = Expr::parse("e-1")
            .expect("parse e-1")
            .eval(&env);
        assert!((v_e_minus_1 - (std::f64::consts::E - 1.0)).abs() < 1e-12, "got {v_e_minus_1}");
    }

    #[test]
    fn adaptive_simpson_propagates_nan_on_poles_and_domain_violations() {
        // Pole at interior dyadic point x = 0.5 (hit at first recursion split)
        let pole_mid = Expr::parse("1 / (x - 0.5)").unwrap();
        assert!(adaptive_simpson(&pole_mid, "x", 0.0, 2.0, 1e-8, 12).is_nan());

        // Pole at deeper dyadic point x = 0.25 on [0, 1]
        let pole_quarter = Expr::parse("1 / (x - 0.25)").unwrap();
        assert!(adaptive_simpson(&pole_quarter, "x", 0.0, 1.0, 1e-8, 12).is_nan());

        // Pole at x = 0 on [-1, 3]
        let inv_x = Expr::parse("1 / x").unwrap();
        assert!(adaptive_simpson(&inv_x, "x", -1.0, 3.0, 1e-8, 12).is_nan());

        // Domain violation sqrt(-1) at left endpoint
        let sqrt_x = Expr::parse("sqrt(x)").unwrap();
        assert!(adaptive_simpson(&sqrt_x, "x", -1.0, 2.0, 1e-8, 12).is_nan());

        // Smooth integrand still integrates to machine accuracy
        let poly = Expr::parse("x^2").unwrap();
        let val = adaptive_simpson(&poly, "x", 0.0, 3.0, 1e-10, 12);
        assert!((val - 9.0).abs() < 1e-10, "got {val}");
    }

    #[test]
    fn gauss_legendre_integrates_degree_2n_minus_1_polynomials_exactly() {
        // GL4 is exact for degree <= 7: integral_0^1 x^7 dx = 1/8 = 0.125
        let p7 = Expr::parse("x^7").expect("parse x^7");
        let gl4 = gauss_legendre_integrate(&p7, "x", 0.0, 1.0, 4, 1);
        assert!((gl4 - 0.125).abs() < 1e-14, "GL4 error on x^7: {gl4}");

        // GL8 is exact for degree <= 15: integral_0^1 x^15 dx = 1/16 = 0.0625
        let p15 = Expr::parse("x^15").expect("parse x^15");
        let gl8 = gauss_legendre_integrate(&p15, "x", 0.0, 1.0, 8, 1);
        assert!((gl8 - 0.0625).abs() < 1e-14, "GL8 error on x^15: {gl8}");
    }

    #[test]
    fn quadrature_benchmark_verifies_empirical_orders_and_exports() {
        let expr = Expr::parse("exp(-x^2)").expect("parse gaussian");
        let report = benchmark_quadrature_convergence(&expr, "x", "exp(-x^2)", 0.0, 2.0);
        assert_eq!(report.schema_version, "calclab_quadrature_benchmark_v1");
        assert!(
            (report.mean_order_midpoint - 2.0).abs() < 0.15,
            "Midpoint order = {}",
            report.mean_order_midpoint
        );
        assert!(
            (report.mean_order_trapezoid - 2.0).abs() < 0.15,
            "Trapezoid order = {}",
            report.mean_order_trapezoid
        );
        assert!(
            (report.mean_order_simpson - 4.0).abs() < 0.25,
            "Simpson order = {}",
            report.mean_order_simpson
        );
        assert!(
            report.gl8_single_panel_error < 1e-9,
            "GL8 single-panel error = {:.2e}",
            report.gl8_single_panel_error
        );
        let json = report.to_json_pretty().expect("json ok");
        assert!(json.contains("calclab_quadrature_benchmark_v1"));
        let csv = report.to_csv();
        assert!(csv.contains("Gauss-Legendre 8-pt"));
    }

    #[test]
    fn root_finding_benchmark_converges_across_all_presets_and_orders_methods() {
        for preset in ["cos", "cubic", "exp", "kepler"] {
            let rep = benchmark_root_finding(preset, 1e-12).expect("valid root preset");
            assert_eq!(rep.schema, "calclab_root_benchmark_v1");
            assert_eq!(rep.rows.len(), 4);
            for row in &rep.rows {
                assert!(row.converged, "method {} did not converge on {preset}", row.method);
                assert!(
                    row.abs_error_vs_ref < 1e-10,
                    "method {} error {:.2e} too large on {preset}",
                    row.method,
                    row.abs_error_vs_ref
                );
            }
            let bisect_iters = rep.rows[0].iterations;
            let newton_iters = rep.rows[2].iterations;
            let brent_iters = rep.rows[3].iterations;
            assert!(newton_iters < bisect_iters);
            assert!(brent_iters < bisect_iters);
            let csv = rep.to_csv();
            assert!(csv.contains("Newton-Raphson"));
            assert!(csv.contains("Brent (Dekker-Brent)"));
        }
        assert!(benchmark_root_finding("unknown_preset", 1e-12).is_none());
    }
}
