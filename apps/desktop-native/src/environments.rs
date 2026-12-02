use rune::TextEdit;
use serde::{Deserialize, Serialize};

pub const MAX_ENVIRONMENTS: usize = 32;
pub const MAX_VARIABLES: usize = 16;
pub const NONE: &str = "No environment";
const MAX_LABEL: usize = 64;

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Selection {
    pub collection: String,
    pub name: String,
}

pub struct Environment {
    pub selection: Selection,
    pub variables: Vec<Variable>,
}

pub struct Variable {
    pub name: TextEdit,
    pub value: TextEdit,
    pub private: bool,
}

impl Variable {
    pub fn new() -> Self {
        Self {
            name: TextEdit::new(""),
            value: TextEdit::new("").secure(),
            private: true,
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct SavedEnvironment {
    selection: Selection,
    variables: Vec<SavedVariable>,
}

#[derive(Deserialize, Serialize)]
struct SavedVariable {
    name: String,
    value: Option<String>,
}

impl Selection {
    pub fn valid(&self) -> bool {
        !self.collection.is_empty()
            && self.collection.len() <= MAX_LABEL
            && !self.name.is_empty()
            && self.name.len() <= MAX_LABEL
            && self.name != NONE
    }
}

impl From<&Environment> for SavedEnvironment {
    fn from(env: &Environment) -> Self {
        Self {
            selection: env.selection.clone(),
            variables: env
                .variables
                .iter()
                .map(|v| SavedVariable {
                    name: v.name.text.clone(),
                    value: (!v.private).then(|| v.value.text.clone()),
                })
                .collect(),
        }
    }
}

impl SavedEnvironment {
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    pub fn valid(&self) -> bool {
        self.selection.valid() && self.variables.len() <= MAX_VARIABLES
    }

    pub fn matches(&self, env: &Environment) -> bool {
        self.selection == env.selection
            && self.variables.len() == env.variables.len()
            && self.variables.iter().zip(&env.variables).all(|(saved, v)| {
                saved.name == v.name.text
                    && saved.value.as_deref() == (!v.private).then_some(v.value.text.as_str())
            })
    }

    pub fn restore(&self) -> Environment {
        Environment {
            selection: self.selection.clone(),
            variables: self
                .variables
                .iter()
                .map(|v| Variable {
                    name: TextEdit::new(&v.name),
                    value: match &v.value {
                        Some(value) => TextEdit::new(value),
                        None => TextEdit::new("").secure(),
                    },
                    private: v.value.is_none(),
                })
                .collect(),
        }
    }
}

pub struct Resolver<'a> {
    variables: &'a [Variable],
    pub used_private: bool,
}

impl<'a> Resolver<'a> {
    pub fn new(env: Option<&'a Environment>) -> Self {
        Self {
            variables: env.map_or(&[], |env| env.variables.as_slice()),
            used_private: false,
        }
    }

    pub fn expand(&mut self, input: &str, limit: usize) -> Result<String, String> {
        let mut output = String::new();
        let mut remaining = input;
        while let Some((prefix, token)) = remaining.split_once("{{") {
            append(&mut output, prefix, limit)?;
            let (name, rest) = token
                .split_once("}}")
                .ok_or("Close each variable with two braces.")?;
            let name = name.trim();
            if name.is_empty()
                || name.len() > MAX_LABEL
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
            {
                return Err(
                    "Use letters, numbers, underscores, dots or hyphens in variable names.".into(),
                );
            }
            let mut matches = self.variables.iter().filter(|v| v.name.text.trim() == name);
            let var = matches.next().ok_or_else(|| {
                format!("Variable {name} is missing from the selected environment.")
            })?;
            if matches.next().is_some() {
                return Err(format!("Variable {name} is defined more than once."));
            }
            if var.private && var.value.text.is_empty() {
                return Err(format!(
                    "Enter a session value for private variable {name}."
                ));
            }
            self.used_private |= var.private;
            append(&mut output, &var.value.text, limit)?;
            remaining = rest;
        }
        append(&mut output, remaining, limit)?;
        Ok(output)
    }
}

fn append(output: &mut String, value: &str, limit: usize) -> Result<(), String> {
    if output.len().saturating_add(value.len()) > limit {
        return Err("Resolved request fields exceed their size limit.".into());
    }
    output.push_str(value);
    Ok(())
}
