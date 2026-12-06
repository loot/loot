// See <https://www.gnu.org/software/gettext/manual/html_node/Plural-forms.html>

use crate::Error;

#[derive(Debug, PartialEq)]
pub(super) struct PluralForms {
    pub(super) nplurals: u32,
    pub(super) plural: Expression,
}

#[derive(Debug, PartialEq)]
pub(super) enum Expression {
    N,
    Number(u32),
    Not(Box<Expression>),
    Binary {
        lhs: Box<Expression>,
        operator: BinaryOperator,
        rhs: Box<Expression>,
    },
    Ternary {
        condition: Box<Expression>,
        true_expression: Box<Expression>,
        false_expression: Box<Expression>,
    },
}

impl Expression {
    pub(super) fn eval(&self, n: u32) -> u32 {
        match self {
            Self::N => n,
            Self::Number(v) => *v,
            Self::Not(e) => u32::from(e.eval(n) == 0),
            Self::Binary { lhs, operator, rhs } => operator.eval(lhs.eval(n), rhs.eval(n)),
            Self::Ternary {
                condition,
                true_expression,
                false_expression,
            } => {
                if condition.eval(n) > 0 {
                    true_expression.eval(n)
                } else {
                    false_expression.eval(n)
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum BinaryOperator {
    And,
    Or,
    EqualTo,
    NotEqualTo,
    LessThanOrEqualTo,
    GreaterThanOrEqualTo,
    LessThan,
    GreaterThan,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

impl BinaryOperator {
    #[expect(
        clippy::integer_division,
        clippy::integer_division_remainder_used,
        reason = "Gettext only allows decimals, and this doesn't need to be constant-time"
    )]
    // plural expressions rely on bools being 1 or 0 for true or false respectively.
    fn eval(self, lhs: u32, rhs: u32) -> u32 {
        match self {
            BinaryOperator::And => u32::from(lhs > 0 && rhs > 0),
            BinaryOperator::Or => u32::from(lhs > 0 || rhs > 0),
            BinaryOperator::EqualTo => u32::from(lhs == rhs),
            BinaryOperator::NotEqualTo => u32::from(lhs != rhs),
            BinaryOperator::LessThanOrEqualTo => u32::from(lhs <= rhs),
            BinaryOperator::GreaterThanOrEqualTo => u32::from(lhs >= rhs),
            BinaryOperator::LessThan => u32::from(lhs < rhs),
            BinaryOperator::GreaterThan => u32::from(lhs > rhs),
            BinaryOperator::Add => lhs + rhs,
            BinaryOperator::Subtract => lhs - rhs,
            BinaryOperator::Multiply => lhs * rhs,
            BinaryOperator::Divide => lhs / rhs,
            BinaryOperator::Remainder => lhs % rhs,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Token {
    N,
    Number(u32),
    Symbol(Symbol),
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::N => write!(f, "n"),
            Token::Number(n) => write!(f, "{n}"),
            Token::Symbol(s) => f.write_str(s.as_str()),
        }
    }
}

struct TokenSlice<'a>(&'a [Token]);

impl std::fmt::Display for TokenSlice<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tokens: Vec<_> = self.0.iter().map(Token::to_string).collect();
        write!(f, "[{}]", tokens.join(","))
    }
}

// Omits [ and ] because I don't think arrays can appear.
// Omits { and } because there can't be multiple statements, and I doubt initialiser lists are relevant.
// Omits , because there can't be multiple statements, function calls or variable declarations.
// Omits ; because there's only one statement and its semicolon is stripped before parsing.
// Omits = because the only variable is n and reassigning it doesn't make sense.
// Omits # because preprocessor macros aren't relevant.
// Omits -> because pointers aren't relevant.
// Omits " and ' because aren't relevant.
// Omits ' and \ because characters aren't relevant.
// Omits & and | and ^ and ~ because bitwise operations aren't relevant and addressof operator probably isn't relevant.
// Omits . because struct field access isn't relevant.
// Omits _ because variables other than n can't exist.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Symbol {
    And,
    Or,
    EqualTo,
    NotEqualTo,
    LessThanOrEqualTo,
    GreaterThanOrEqualTo,
    LessThan,
    GreaterThan,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Not,
    QuestionMark,
    Colon,
    OpenParenthesis,
    CloseParenthesis,
}

impl Symbol {
    fn new(bytes: &[u8]) -> Option<(Self, &[u8])> {
        match bytes {
            [b'&', b'&', rem @ ..] => Some((Self::And, rem)),
            [b'|', b'|', rem @ ..] => Some((Self::Or, rem)),
            [b'=', b'=', rem @ ..] => Some((Self::EqualTo, rem)),
            [b'!', b'=', rem @ ..] => Some((Self::NotEqualTo, rem)),
            [b'<', b'=', rem @ ..] => Some((Self::LessThanOrEqualTo, rem)),
            [b'>', b'=', rem @ ..] => Some((Self::GreaterThanOrEqualTo, rem)),
            [b'<', rem @ ..] => Some((Self::LessThan, rem)),
            [b'>', rem @ ..] => Some((Self::GreaterThan, rem)),
            [b'+', rem @ ..] => Some((Self::Add, rem)),
            [b'-', rem @ ..] => Some((Self::Subtract, rem)),
            [b'*', rem @ ..] => Some((Self::Multiply, rem)),
            [b'/', rem @ ..] => Some((Self::Divide, rem)),
            [b'%', rem @ ..] => Some((Self::Remainder, rem)),
            [b'!', rem @ ..] => Some((Self::Not, rem)),
            [b'?', rem @ ..] => Some((Self::QuestionMark, rem)),
            [b':', rem @ ..] => Some((Self::Colon, rem)),
            [b'(', rem @ ..] => Some((Self::OpenParenthesis, rem)),
            [b')', rem @ ..] => Some((Self::CloseParenthesis, rem)),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Symbol::And => "&&",
            Symbol::Or => "||",
            Symbol::EqualTo => "==",
            Symbol::NotEqualTo => "!=",
            Symbol::LessThanOrEqualTo => "<=",
            Symbol::GreaterThanOrEqualTo => ">=",
            Symbol::LessThan => "<",
            Symbol::GreaterThan => ">",
            Symbol::Add => "+",
            Symbol::Subtract => "-",
            Symbol::Multiply => "*",
            Symbol::Divide => "/",
            Symbol::Remainder => "%",
            Symbol::Not => "!",
            Symbol::QuestionMark => "?",
            Symbol::Colon => ":",
            Symbol::OpenParenthesis => "(",
            Symbol::CloseParenthesis => ")",
        }
    }
}

impl From<BinaryOperator> for Symbol {
    fn from(value: BinaryOperator) -> Self {
        match value {
            BinaryOperator::And => Self::And,
            BinaryOperator::Or => Self::Or,
            BinaryOperator::EqualTo => Self::EqualTo,
            BinaryOperator::NotEqualTo => Self::NotEqualTo,
            BinaryOperator::LessThanOrEqualTo => Self::LessThanOrEqualTo,
            BinaryOperator::GreaterThanOrEqualTo => Self::GreaterThanOrEqualTo,
            BinaryOperator::LessThan => Self::LessThan,
            BinaryOperator::GreaterThan => Self::GreaterThan,
            BinaryOperator::Add => Self::Add,
            BinaryOperator::Subtract => Self::Subtract,
            BinaryOperator::Multiply => Self::Multiply,
            BinaryOperator::Divide => Self::Divide,
            BinaryOperator::Remainder => Self::Remainder,
        }
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

pub(super) fn parse_plural_forms(plural_forms: &[u8]) -> Result<PluralForms, Error> {
    const NPLURALS: &[u8] = b"nplurals".as_slice();
    const PLURAL: &[u8] = b"plural".as_slice();

    let plural_forms = plural_forms.trim_ascii();

    let mut expressions = plural_forms.splitn(2, |b| *b == b';');
    let first = expressions
        .next()
        .ok_or_else(|| {
            format!(
                "Plural-Forms is invalid: could not get nplurals in \"{}\"",
                plural_forms.escape_ascii()
            )
        })?
        .trim_ascii_end();
    let second = expressions
        .next()
        .ok_or_else(|| {
            format!(
                "Plural-Forms is invalid: could not get second expression in \"{}\"",
                plural_forms.escape_ascii()
            )
        })?
        .trim_ascii_start();

    if !first.starts_with(NPLURALS) {
        return Err(format!(
            "Plural-Forms is invalid: \"{}\" is not an nplurals expression",
            plural_forms.escape_ascii()
        )
        .into());
    }

    let nplurals = first.splitn(2, |b| *b == b'=').nth(1).ok_or_else(|| {
        format!(
            "Plural-Forms is invalid: no '=' in nplurals expression \"{}\"",
            first.escape_ascii()
        )
    })?;
    let nplurals = parse_number(nplurals).map_err(|e| {
        format!(
            "Plural-Forms is invalid: {} in \"{}\"",
            e,
            first.escape_ascii()
        )
    })?;

    if !second.starts_with(PLURAL) {
        return Err(format!(
            "Plural-Forms is invalid: \"{}\" is not a plural expression",
            second.escape_ascii()
        )
        .into());
    }

    let plural = second.splitn(2, |b| *b == b'=').nth(1).ok_or_else(|| {
        format!(
            "Plural-Forms is invalid: no '=' in plural expression \"{}\"",
            second.escape_ascii()
        )
    })?;

    let plural = plural.strip_suffix(b";").unwrap_or(plural);

    let plural_tokens = tokenise_plural(plural)
        .map_err(|e| format!("Plural-Forms is invalid: plural expression is invalid: {e}"))?;
    let plural_expression = parse_tokens(&plural_tokens)
        .map_err(|e| format!("Plural-Forms is invalid: plural expression is invalid: {e}"))?;

    Ok(PluralForms {
        nplurals,
        plural: plural_expression,
    })
}

fn tokenise_plural(plural: &[u8]) -> Result<Vec<Token>, Error> {
    let mut remainder = plural.trim_ascii();

    let mut tokens = Vec::new();
    while !remainder.is_empty() {
        if let Some((b'n', rem)) = remainder.split_first() {
            remainder = rem.trim_ascii_start();
            tokens.push(Token::N);
        } else if let Some((symbol, rem)) = Symbol::new(remainder) {
            remainder = rem.trim_ascii_start();
            tokens.push(Token::Symbol(symbol));
        } else if remainder.first().is_some_and(u8::is_ascii_digit) {
            if let Some((digits, rem)) = remainder
                .iter()
                .position(|b| !b.is_ascii_digit())
                .map(|i| remainder.split_at(i))
            {
                remainder = rem.trim_ascii_start();
                tokens.push(Token::Number(parse_number(digits)?));
            } else {
                tokens.push(Token::Number(parse_number(remainder)?));
                break;
            }
        } else {
            return Err(format!(
                "unrecognised token starting at \"{}\"",
                remainder.escape_ascii()
            )
            .into());
        }
    }

    Ok(tokens)
}

fn parse_number(digits: &[u8]) -> Result<u32, Error> {
    use std::str::FromStr;

    let digits = digits.trim_ascii();

    if digits.is_empty() {
        Err("no bytes given to parse as a number".into())
    } else {
        Ok(u32::from_str(str::from_utf8(digits)?)
            .map_err(|e| format!("{} \"{}\"", e, digits.escape_ascii()))?)
    }
}

fn split_once_in_expression(
    tokens: &[Token],
    split_on_symbol: Symbol,
) -> Option<(&[Token], &[Token])> {
    let mut open_parentheses: i32 = 0;

    let index = tokens.iter().position(|t| match t {
        Token::Symbol(Symbol::OpenParenthesis) => {
            open_parentheses += 1_i32;
            false
        }
        Token::Symbol(Symbol::CloseParenthesis) => {
            open_parentheses -= 1_i32;
            false
        }
        Token::Symbol(s) if *s == split_on_symbol => open_parentheses == 0_i32,
        Token::N | Token::Number(_) | Token::Symbol(_) => false,
    })?;

    let (a, b) = tokens.split_at(index);

    Some((a, b.get(1..).unwrap_or_default()))
}

fn try_parse_ternary(tokens: &[Token]) -> Result<Option<Expression>, Error> {
    if let Some((condition, expressions)) = split_once_in_expression(tokens, Symbol::QuestionMark) {
        if let Some((true_expr, false_expr)) = split_once_in_expression(expressions, Symbol::Colon)
        {
            if true_expr.is_empty() {
                return Err(format!(
                    "ternary colon has no then expression in {}",
                    TokenSlice(tokens)
                )
                .into());
            }
            if false_expr.is_empty() {
                return Err(format!(
                    "ternary colon has no else expression in {}",
                    TokenSlice(tokens)
                )
                .into());
            }

            let condition = parse_tokens(condition)?;
            let true_expr = parse_tokens(true_expr)?;
            let false_expr = parse_tokens(false_expr)?;

            Ok(Some(Expression::Ternary {
                condition: Box::new(condition),
                true_expression: Box::new(true_expr),
                false_expression: Box::new(false_expr),
            }))
        } else {
            Err(format!(
                "could not find colon for ternary expression {}",
                TokenSlice(tokens)
            )
            .into())
        }
    } else {
        Ok(None)
    }
}

fn try_parse_binary_expr(
    tokens: &[Token],
    operator: BinaryOperator,
) -> Result<Option<Expression>, Error> {
    let symbol = Symbol::from(operator);
    if let Some((lhs, rhs)) = split_once_in_expression(tokens, symbol) {
        if lhs.is_empty() {
            Err(format!(
                "\"{}\" operator has no left-hand expression in {}",
                symbol,
                TokenSlice(tokens)
            )
            .into())
        } else if rhs.is_empty() {
            Err(format!(
                "\"{}\" operator has no right-hand expression in {}",
                symbol,
                TokenSlice(tokens)
            )
            .into())
        } else {
            let lhs = parse_tokens(lhs)?;
            let rhs = parse_tokens(rhs)?;

            Ok(Some(Expression::Binary {
                lhs: Box::new(lhs),
                operator,
                rhs: Box::new(rhs),
            }))
        }
    } else {
        Ok(None)
    }
}

fn parse_tokens(tokens: &[Token]) -> Result<Expression, Error> {
    // This is not a total ordering, since some operators have the same precedence level, so their relative order doesn't really matter.
    const ASCENDING_PRECEDENCE: [BinaryOperator; 13] = [
        BinaryOperator::Or,
        BinaryOperator::And,
        BinaryOperator::EqualTo,
        BinaryOperator::NotEqualTo,
        BinaryOperator::LessThan,
        BinaryOperator::LessThanOrEqualTo,
        BinaryOperator::GreaterThan,
        BinaryOperator::GreaterThanOrEqualTo,
        BinaryOperator::Add,
        BinaryOperator::Subtract,
        BinaryOperator::Multiply,
        BinaryOperator::Divide,
        BinaryOperator::Remainder,
    ];

    if tokens.is_empty() {
        return Err("token stream is empty".into());
    }

    if tokens.len() == 1 {
        if let [Token::N] = tokens {
            return Ok(Expression::N);
        }

        if let [Token::Number(n)] = tokens {
            return Ok(Expression::Number(*n));
        }

        return Err(format!("invalid single-token stream: {}", TokenSlice(tokens)).into());
    }

    // Look for a ternary expression first, since the conditional operator has lowest precedence.
    if let Some(expr) = try_parse_ternary(tokens)? {
        return Ok(expr);
    }

    // Handle unary plus (which doesn't do anything) first so that it doesn't
    // get confused for the addition operator.
    if let Some((Token::Symbol(Symbol::Add), rem)) = tokens.split_first() {
        return parse_tokens(rem);
    }

    for operator in ASCENDING_PRECEDENCE {
        if let Some(expr) = try_parse_binary_expr(tokens, operator)? {
            return Ok(expr);
        }
    }

    // Now handle parentheses and logical not operator.
    match tokens.split_first() {
        Some((Token::Symbol(Symbol::OpenParenthesis), rem)) => {
            // Find the corresponding closing parenthesis.
            let mut open: i32 = 1;
            let close_pos = rem.iter().position(|b| {
                match b {
                    Token::Symbol(Symbol::OpenParenthesis) => open += 1_i32,
                    Token::Symbol(Symbol::CloseParenthesis) => open -= 1_i32,
                    Token::N | Token::Number(_) | Token::Symbol(_) => {}
                }
                open == 0_i32
            });

            match close_pos {
                #[expect(clippy::indexing_slicing, reason = "Index is checked")]
                Some(p) if p == rem.len() - 1 => parse_tokens(&rem[..p]),
                Some(_) => Err(format!(
                    "closing parenthesis with trailing tokens: {}",
                    TokenSlice(tokens)
                )
                .into()),
                None => {
                    Err(format!("unbalanced opening parenthesis in {}", TokenSlice(tokens)).into())
                }
            }
        }
        Some((Token::Symbol(Symbol::Not), rem)) => {
            Ok(Expression::Not(Box::new(parse_tokens(rem)?)))
        }
        // Not handled: prefix increment operator, prefix decrement operator.
        _ => Err(format!("unmatched tokens: {tokens:?}").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod parse_plural_forms {
        use super::*;

        #[test]
        fn should_error_on_invalid_strings() {
            assert_eq!(
                "Plural-Forms is invalid: could not get second expression in \"\"",
                parse_plural_forms(b"").unwrap_err().to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: \";\" is not an nplurals expression",
                parse_plural_forms(b";").unwrap_err().to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: no '=' in nplurals expression \"nplurals\"",
                parse_plural_forms(b"nplurals;").unwrap_err().to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: no bytes given to parse as a number in \"nplurals=\"",
                parse_plural_forms(b"nplurals=;").unwrap_err().to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: invalid digit found in string \"7n\" in \"nplurals=7n\"",
                parse_plural_forms(b"nplurals=7n;").unwrap_err().to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: \"\" is not a plural expression",
                parse_plural_forms(b"nplurals=1;").unwrap_err().to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: no '=' in plural expression \"plural\"",
                parse_plural_forms(b"nplurals=1;plural")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: unrecognised token starting at \"v\"",
                parse_plural_forms(b"nplurals=1;plural=v")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: token stream is empty",
                parse_plural_forms(b"nplurals=1;plural=")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: invalid single-token stream: [!]",
                parse_plural_forms(b"nplurals=1;plural=!")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: could not find colon for ternary expression [1,?]",
                parse_plural_forms(b"nplurals=1;plural=1 ? ")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: ternary colon has no then expression in [1,?,:]",
                parse_plural_forms(b"nplurals=1;plural=1 ? :")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: ternary colon has no else expression in [1,?,2,:]",
                parse_plural_forms(b"nplurals=1;plural=1 ? 2 :")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: \"||\" operator has no left-hand expression in [||,n]",
                parse_plural_forms(b"nplurals=1;plural=||n")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: \"&&\" operator has no right-hand expression in [1,&&]",
                parse_plural_forms(b"nplurals=1;plural=1&&")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: closing parenthesis with trailing tokens: [(,1,==,1,),2]",
                parse_plural_forms(b"nplurals=1;plural=(1==1)2")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: unbalanced opening parenthesis in [(,1,!=,(,2,)]",
                parse_plural_forms(b"nplurals=1;plural=(1!=(2)")
                    .unwrap_err()
                    .to_string()
            );

            assert_eq!(
                "Plural-Forms is invalid: plural expression is invalid: \"-\" operator has no left-hand expression in [-,1]",
                parse_plural_forms(b"nplurals=1;plural=-1")
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn should_succeed_with_one_form() {
            let plural_forms = "nplurals=1; plural=0;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 1,
                    plural: Expression::Number(0)
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
        }

        #[test]
        fn should_succeed_with_two_forms_one_singular() {
            let plural_forms = "nplurals=2; plural=n != 1;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 2,
                    plural: Expression::Binary {
                        lhs: Box::new(Expression::N),
                        operator: BinaryOperator::NotEqualTo,
                        rhs: Box::new(Expression::Number(1))
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(1, parsed.plural.eval(3));
        }

        #[test]
        fn should_succeed_with_two_forms_singular_zero_and_one() {
            let plural_forms = "nplurals=2; plural=n>1;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 2,
                    plural: Expression::Binary {
                        lhs: Box::new(Expression::N),
                        operator: BinaryOperator::GreaterThan,
                        rhs: Box::new(Expression::Number(1))
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(1, parsed.plural.eval(3));
        }

        #[test]
        fn should_succeed_with_three_forms_special_zero() {
            let plural_forms = "nplurals=3; plural=n%10==1 && n%100!=11 ? 0 : n != 0 ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(10))
                                }),
                                operator: BinaryOperator::EqualTo,
                                rhs: Box::new(Expression::Number(1))
                            }),
                            operator: BinaryOperator::And,
                            rhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(100))
                                }),
                                operator: BinaryOperator::NotEqualTo,
                                rhs: Box::new(Expression::Number(11))
                            })
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::N),
                                operator: BinaryOperator::NotEqualTo,
                                rhs: Box::new(Expression::Number(0))
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(0, parsed.plural.eval(21));
            assert_eq!(1, parsed.plural.eval(3));
            assert_eq!(2, parsed.plural.eval(0));
        }

        #[test]
        fn should_succeed_with_three_forms_special_one_and_two() {
            let plural_forms = "nplurals=3; plural=n==1 ? 0 : n==2 ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::N),
                            operator: BinaryOperator::EqualTo,
                            rhs: Box::new(Expression::Number(1))
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::N),
                                operator: BinaryOperator::EqualTo,
                                rhs: Box::new(Expression::Number(2))
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(1, parsed.plural.eval(2));
            assert_eq!(2, parsed.plural.eval(5));
        }

        #[test]
        fn should_succeed_with_three_forms_romanian() {
            let plural_forms =
                "nplurals=3; plural=n==1 ? 0 : (n==0 || (n%100 > 0 && n%100 < 20)) ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::N),
                            operator: BinaryOperator::EqualTo,
                            rhs: Box::new(Expression::Number(1))
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::EqualTo,
                                    rhs: Box::new(Expression::Number(0))
                                }),
                                operator: BinaryOperator::Or,
                                rhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(100))
                                        }),
                                        operator: BinaryOperator::GreaterThan,
                                        rhs: Box::new(Expression::Number(0))
                                    }),
                                    operator: BinaryOperator::And,
                                    rhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(100))
                                        }),
                                        operator: BinaryOperator::LessThan,
                                        rhs: Box::new(Expression::Number(20))
                                    })
                                })
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(1, parsed.plural.eval(0));
            assert_eq!(1, parsed.plural.eval(101));
            assert_eq!(2, parsed.plural.eval(23));
            assert_eq!(2, parsed.plural.eval(123));
        }

        #[test]
        fn should_succeed_with_three_forms_lithuanian() {
            let plural_forms = "nplurals=3; plural=n%10==1 && n%100!=11 ? 0 : n%10>=2 && (n%100<10 || n%100>=20) ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(10))
                                }),
                                operator: BinaryOperator::EqualTo,
                                rhs: Box::new(Expression::Number(1))
                            }),
                            operator: BinaryOperator::And,
                            rhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(100))
                                }),
                                operator: BinaryOperator::NotEqualTo,
                                rhs: Box::new(Expression::Number(11))
                            }),
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::N),
                                        operator: BinaryOperator::Remainder,
                                        rhs: Box::new(Expression::Number(10))
                                    }),
                                    operator: BinaryOperator::GreaterThanOrEqualTo,
                                    rhs: Box::new(Expression::Number(2))
                                }),
                                operator: BinaryOperator::And,
                                rhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(100))
                                        }),
                                        operator: BinaryOperator::LessThan,
                                        rhs: Box::new(Expression::Number(10))
                                    }),
                                    operator: BinaryOperator::Or,
                                    rhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(100))
                                        }),
                                        operator: BinaryOperator::GreaterThanOrEqualTo,
                                        rhs: Box::new(Expression::Number(20))
                                    }),
                                })
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(21));
            assert_eq!(1, parsed.plural.eval(5));
            assert_eq!(1, parsed.plural.eval(25));
            assert_eq!(2, parsed.plural.eval(11));
            assert_eq!(2, parsed.plural.eval(118));
        }

        #[test]
        fn should_succeed_with_three_forms_russian() {
            let plural_forms = "nplurals=3; plural=n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(10))
                                }),
                                operator: BinaryOperator::EqualTo,
                                rhs: Box::new(Expression::Number(1))
                            }),
                            operator: BinaryOperator::And,
                            rhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(100))
                                }),
                                operator: BinaryOperator::NotEqualTo,
                                rhs: Box::new(Expression::Number(11))
                            }),
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::N),
                                        operator: BinaryOperator::Remainder,
                                        rhs: Box::new(Expression::Number(10))
                                    }),
                                    operator: BinaryOperator::GreaterThanOrEqualTo,
                                    rhs: Box::new(Expression::Number(2))
                                }),
                                operator: BinaryOperator::And,
                                rhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(10))
                                        }),
                                        operator: BinaryOperator::LessThanOrEqualTo,
                                        rhs: Box::new(Expression::Number(4))
                                    }),
                                    operator: BinaryOperator::And,
                                    rhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::LessThan,
                                            rhs: Box::new(Expression::Number(10))
                                        }),
                                        operator: BinaryOperator::Or,
                                        rhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::GreaterThanOrEqualTo,
                                            rhs: Box::new(Expression::Number(20))
                                        }),
                                    })
                                })
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(21));
            assert_eq!(1, parsed.plural.eval(4));
            assert_eq!(1, parsed.plural.eval(23));
            assert_eq!(2, parsed.plural.eval(11));
            assert_eq!(2, parsed.plural.eval(118));
        }

        #[test]
        fn should_succeed_with_three_forms_czech() {
            let plural_forms = "nplurals=3; plural=(n==1) ? 0 : (n>=2 && n<=4) ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::N),
                            operator: BinaryOperator::EqualTo,
                            rhs: Box::new(Expression::Number(1))
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::GreaterThanOrEqualTo,
                                    rhs: Box::new(Expression::Number(2))
                                }),
                                operator: BinaryOperator::And,
                                rhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::LessThanOrEqualTo,
                                    rhs: Box::new(Expression::Number(4))
                                })
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(1, parsed.plural.eval(3));
            assert_eq!(2, parsed.plural.eval(5));
        }

        #[test]
        fn should_succeed_with_three_forms_polish() {
            let plural_forms = "nplurals=3; plural=n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 3,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::N),
                            operator: BinaryOperator::EqualTo,
                            rhs: Box::new(Expression::Number(1))
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::N),
                                        operator: BinaryOperator::Remainder,
                                        rhs: Box::new(Expression::Number(10))
                                    }),
                                    operator: BinaryOperator::GreaterThanOrEqualTo,
                                    rhs: Box::new(Expression::Number(2))
                                }),
                                operator: BinaryOperator::And,
                                rhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(10))
                                        }),
                                        operator: BinaryOperator::LessThanOrEqualTo,
                                        rhs: Box::new(Expression::Number(4))
                                    }),
                                    operator: BinaryOperator::And,
                                    rhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::LessThan,
                                            rhs: Box::new(Expression::Number(10))
                                        }),
                                        operator: BinaryOperator::Or,
                                        rhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::GreaterThanOrEqualTo,
                                            rhs: Box::new(Expression::Number(20))
                                        })
                                    })
                                })
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Number(2))
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(1));
            assert_eq!(1, parsed.plural.eval(3));
            assert_eq!(1, parsed.plural.eval(103));
            assert_eq!(2, parsed.plural.eval(125));
        }

        #[test]
        fn should_succeed_with_four_forms_slovenian() {
            let plural_forms =
                "nplurals=4; plural=n%100==1 ? 0 : n%100==2 ? 1 : n%100==3 || n%100==4 ? 2 : 3;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 4,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::N),
                                operator: BinaryOperator::Remainder,
                                rhs: Box::new(Expression::Number(100))
                            }),
                            operator: BinaryOperator::EqualTo,
                            rhs: Box::new(Expression::Number(1))
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::Remainder,
                                    rhs: Box::new(Expression::Number(100))
                                }),
                                operator: BinaryOperator::EqualTo,
                                rhs: Box::new(Expression::Number(2))
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Ternary {
                                condition: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(100))
                                        }),
                                        operator: BinaryOperator::EqualTo,
                                        rhs: Box::new(Expression::Number(3))
                                    }),
                                    operator: BinaryOperator::Or,
                                    rhs: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::N),
                                            operator: BinaryOperator::Remainder,
                                            rhs: Box::new(Expression::Number(100))
                                        }),
                                        operator: BinaryOperator::EqualTo,
                                        rhs: Box::new(Expression::Number(4))
                                    })
                                }),
                                true_expression: Box::new(Expression::Number(2)),
                                false_expression: Box::new(Expression::Number(3))
                            })
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(101));
            assert_eq!(1, parsed.plural.eval(202));
            assert_eq!(2, parsed.plural.eval(303));
            assert_eq!(2, parsed.plural.eval(404));
            assert_eq!(3, parsed.plural.eval(505));
        }

        #[test]
        fn should_succeed_with_six_forms_arabic() {
            let plural_forms = "nplurals=6; plural=n==0 ? 0 : n==1 ? 1 : n==2 ? 2 : n%100>=3 && n%100<=10 ? 3 : n%100>=11 ? 4 : 5;";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 6,
                    plural: Expression::Ternary {
                        condition: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::N),
                            operator: BinaryOperator::EqualTo,
                            rhs: Box::new(Expression::Number(0))
                        }),
                        true_expression: Box::new(Expression::Number(0)),
                        false_expression: Box::new(Expression::Ternary {
                            condition: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::N),
                                operator: BinaryOperator::EqualTo,
                                rhs: Box::new(Expression::Number(1))
                            }),
                            true_expression: Box::new(Expression::Number(1)),
                            false_expression: Box::new(Expression::Ternary {
                                condition: Box::new(Expression::Binary {
                                    lhs: Box::new(Expression::N),
                                    operator: BinaryOperator::EqualTo,
                                    rhs: Box::new(Expression::Number(2))
                                }),
                                true_expression: Box::new(Expression::Number(2)),
                                false_expression: Box::new(Expression::Ternary {
                                    condition: Box::new(Expression::Binary {
                                        lhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::GreaterThanOrEqualTo,
                                            rhs: Box::new(Expression::Number(3))
                                        }),
                                        operator: BinaryOperator::And,
                                        rhs: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::LessThanOrEqualTo,
                                            rhs: Box::new(Expression::Number(10))
                                        })
                                    }),
                                    true_expression: Box::new(Expression::Number(3)),
                                    false_expression: Box::new(Expression::Ternary {
                                        condition: Box::new(Expression::Binary {
                                            lhs: Box::new(Expression::Binary {
                                                lhs: Box::new(Expression::N),
                                                operator: BinaryOperator::Remainder,
                                                rhs: Box::new(Expression::Number(100))
                                            }),
                                            operator: BinaryOperator::GreaterThanOrEqualTo,
                                            rhs: Box::new(Expression::Number(11))
                                        }),
                                        true_expression: Box::new(Expression::Number(4)),
                                        false_expression: Box::new(Expression::Number(5)),
                                    })
                                })
                            })
                        })
                    }
                }
            );

            assert_eq!(0, parsed.plural.eval(0));
            assert_eq!(1, parsed.plural.eval(1));
            assert_eq!(2, parsed.plural.eval(2));
            assert_eq!(3, parsed.plural.eval(104));
            assert_eq!(4, parsed.plural.eval(125));
            assert_eq!(5, parsed.plural.eval(102));
        }

        #[test]
        fn should_succeed_with_arithmetic_operators_and_logical_not() {
            let plural_forms = "nplurals=1; plural=!(5*1-6/3++4)";

            let parsed = parse_plural_forms(plural_forms.as_bytes()).unwrap();

            assert_eq!(
                parsed,
                PluralForms {
                    nplurals: 1,
                    plural: Expression::Not(Box::new(Expression::Binary {
                        lhs: Box::new(Expression::Binary {
                            lhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Number(5)),
                                operator: BinaryOperator::Multiply,
                                rhs: Box::new(Expression::Number(1)),
                            }),
                            operator: BinaryOperator::Subtract,
                            rhs: Box::new(Expression::Binary {
                                lhs: Box::new(Expression::Number(6)),
                                operator: BinaryOperator::Divide,
                                rhs: Box::new(Expression::Number(3)),
                            })
                        }),
                        operator: BinaryOperator::Add,
                        rhs: Box::new(Expression::Number(4))
                    }))
                }
            );

            assert_eq!(0, parsed.plural.eval(5));
        }
    }

    #[test]
    fn symbol_as_str_should_return_expected_values() {
        assert_eq!("&&", Symbol::And.as_str());
        assert_eq!("||", Symbol::Or.as_str());
        assert_eq!("==", Symbol::EqualTo.as_str());
        assert_eq!("!=", Symbol::NotEqualTo.as_str());
        assert_eq!("<=", Symbol::LessThanOrEqualTo.as_str());
        assert_eq!(">=", Symbol::GreaterThanOrEqualTo.as_str());
        assert_eq!("<", Symbol::LessThan.as_str());
        assert_eq!(">", Symbol::GreaterThan.as_str());
        assert_eq!("+", Symbol::Add.as_str());
        assert_eq!("-", Symbol::Subtract.as_str());
        assert_eq!("*", Symbol::Multiply.as_str());
        assert_eq!("/", Symbol::Divide.as_str());
        assert_eq!("%", Symbol::Remainder.as_str());
        assert_eq!("!", Symbol::Not.as_str());
        assert_eq!("?", Symbol::QuestionMark.as_str());
        assert_eq!(":", Symbol::Colon.as_str());
        assert_eq!("(", Symbol::OpenParenthesis.as_str());
        assert_eq!(")", Symbol::CloseParenthesis.as_str());
    }
}
