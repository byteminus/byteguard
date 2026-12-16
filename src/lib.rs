//! Compare an application route authorization inventory with a reviewed baseline.
//!
//! This is a declaration-level regression check, not a runtime security audit.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

/// Authorization declared for a route. Named policies must match exactly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Access {
    Public,
    Authenticated,
    Policy(String),
}

impl Access {
    fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            "public" => Ok(Self::Public),
            "authenticated" => Ok(Self::Authenticated),
            _ => match value.strip_prefix("policy:") {
                Some(name)
                    if !name.is_empty()
                        && name.bytes().all(|b| {
                            b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':')
                        }) =>
                {
                    Ok(Self::Policy(name.to_owned()))
                }
                _ => Err("access must be public, authenticated, or policy:<name>"),
            },
        }
    }
}

impl fmt::Display for Access {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Public => f.write_str("public"),
            Self::Authenticated => f.write_str("authenticated"),
            Self::Policy(name) => write!(f, "policy:{name}"),
        }
    }
}

/// A method and exact path template, without normalization.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct RouteKey {
    method: String,
    path: String,
}

impl RouteKey {
    pub fn method(&self) -> &str {
        &self.method
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    fn parse(method: &str, path: &str) -> Result<Self, &'static str> {
        // Require explicit uppercase methods. Wildcard methods are deliberately unsupported.
        if !matches!(
            method,
            "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS" | "CONNECT" | "TRACE"
        ) {
            return Err("unsupported HTTP method; use an explicit uppercase standard method");
        }
        if !path.starts_with('/')
            || path.starts_with("//")
            || path.chars().any(|c| c.is_whitespace() || c.is_control())
            || path.chars().any(|c| matches!(c, '?' | '#' | '\\'))
        {
            return Err(
                "path must be an absolute route template without query, fragment, or whitespace",
            );
        }
        Ok(Self {
            method: method.to_owned(),
            path: path.to_owned(),
        })
    }
}

impl fmt::Display for RouteKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.method, self.path)
    }
}

/// A malformed route inventory. Line numbers refer to the input file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseError {
    pub line: Option<usize>,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl Error for ParseError {}

/// Validated set of unique routes. An empty inventory is rejected to avoid a silent pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inventory(BTreeMap<RouteKey, Access>);

impl Inventory {
    /// Parse three tab-separated fields: METHOD, PATH, ACCESS.
    /// Blank lines and lines beginning with `#` (after leading whitespace) are ignored.
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let mut routes = BTreeMap::new();
        for (index, line) in input.lines().enumerate() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let invalid = |message: &str| ParseError {
                line: Some(index + 1),
                message: message.to_owned(),
            };
            let mut fields = line.split('\t');
            let method = fields.next().ok_or_else(|| invalid("missing method"))?;
            let path = fields.next().ok_or_else(|| invalid("missing path"))?;
            let access = fields.next().ok_or_else(|| invalid("missing access"))?;
            if fields.next().is_some() {
                return Err(invalid("expected exactly three tab-separated fields"));
            }
            let key = RouteKey::parse(method, path).map_err(invalid)?;
            let access = Access::parse(access).map_err(invalid)?;
            if routes.contains_key(&key) {
                return Err(invalid(&format!("duplicate route: {key}")));
            }
            routes.insert(key, access);
        }
        if routes.is_empty() {
            return Err(ParseError {
                line: None,
                message: "inventory is empty".to_owned(),
            });
        }
        Ok(Self(routes))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn routes(&self) -> impl Iterator<Item = (&RouteKey, &Access)> {
        self.0.iter()
    }
}

/// A difference from the reviewed authorization policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Finding {
    Missing {
        route: RouteKey,
        expected: Access,
    },
    Undeclared {
        route: RouteKey,
        actual: Access,
    },
    Changed {
        route: RouteKey,
        expected: Access,
        actual: Access,
    },
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { route, expected } => {
                write!(f, "MISSING {route}: expected {expected}")
            }
            Self::Undeclared { route, actual } => {
                write!(f, "UNDECLARED {route}: observed {actual}")
            }
            Self::Changed {
                route,
                expected,
                actual,
            } => write!(f, "CHANGED {route}: expected {expected}, observed {actual}"),
        }
    }
}

/// Compare a reviewed baseline with a current route inventory.
/// Both stronger and weaker declared policies require explicit baseline review.
/// Findings are deterministic: baseline differences first, then undeclared routes,
/// each in method/path order.
#[must_use]
pub fn compare(expected: &Inventory, actual: &Inventory) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (route, access) in expected.routes() {
        match actual.0.get(route) {
            None => findings.push(Finding::Missing {
                route: route.clone(),
                expected: access.clone(),
            }),
            Some(observed) if observed != access => findings.push(Finding::Changed {
                route: route.clone(),
                expected: access.clone(),
                actual: observed.clone(),
            }),
            Some(_) => {}
        }
    }
    for (route, access) in actual.routes() {
        if !expected.0.contains_key(route) {
            findings.push(Finding::Undeclared {
                route: route.clone(),
                actual: access.clone(),
            });
        }
    }
    findings
}
