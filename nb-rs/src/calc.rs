//! Calculator: + - × ÷ ^ %, parentheses, unary minus, decimals; recursive descent.

pub fn eval(s: &str) -> Option<f64> {
    let t: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).map(|c| match c { '×' | 'x' | 'X' => '*', '÷' | ':' => '/', ',' => '.', '−' => '-', c => c }).collect();
    let mut p = 0;
    let v = expr(&t, &mut p)?;
    (p == t.len() && v.is_finite()).then_some(v)
}

fn expr(t: &[char], p: &mut usize) -> Option<f64> {
    let mut v = term(t, p)?;
    while *p < t.len() && (t[*p] == '+' || t[*p] == '-') { let op = t[*p]; *p += 1; let r = term(t, p)?; if op == '+' { v += r } else { v -= r } }
    Some(v)
}
fn term(t: &[char], p: &mut usize) -> Option<f64> {
    let mut v = power(t, p)?;
    while *p < t.len() && (t[*p] == '*' || t[*p] == '/') { let op = t[*p]; *p += 1; let r = power(t, p)?; if op == '*' { v *= r } else { v /= r } }
    Some(v)
}
fn power(t: &[char], p: &mut usize) -> Option<f64> {
    let b = unary(t, p)?;
    if *p < t.len() && t[*p] == '^' { *p += 1; let e = power(t, p)?; return Some(b.powf(e)); }
    Some(b)
}
fn unary(t: &[char], p: &mut usize) -> Option<f64> {
    if *p < t.len() && t[*p] == '-' { *p += 1; return unary(t, p).map(|v| -v); }
    if *p < t.len() && t[*p] == '+' { *p += 1; return unary(t, p); }
    let mut v = atom(t, p)?;
    while *p < t.len() && t[*p] == '%' { *p += 1; v /= 100.0; }
    Some(v)
}
fn atom(t: &[char], p: &mut usize) -> Option<f64> {
    if *p < t.len() && t[*p] == '(' { *p += 1; let v = expr(t, p)?; if *p < t.len() && t[*p] == ')' { *p += 1; } return Some(v); }
    let st = *p;
    while *p < t.len() && (t[*p].is_ascii_digit() || t[*p] == '.') { *p += 1; }
    t[st..*p].iter().collect::<String>().parse().ok()
}

/// Display: integers without decimals, otherwise up to 10 significant decimals.
pub fn fmt(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { return format!("{}", v as i64); }
    let s = format!("{:.10}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basics() {
        assert_eq!(eval("2+2*2"), Some(6.0));
        assert_eq!(eval("(2+2)*2"), Some(8.0));
        assert_eq!(eval("2^3^2"), Some(512.0));
        assert_eq!(eval("-3+5"), Some(2.0));
        assert_eq!(eval("50%"), Some(0.5));
        assert_eq!(eval("10÷4"), Some(2.5));
        assert_eq!(eval("1/0"), None);
        assert_eq!(eval("2+"), None);
        assert_eq!(fmt(2.5), "2.5");
        assert_eq!(fmt(6.0), "6");
    }
}
