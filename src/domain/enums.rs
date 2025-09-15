use std::fmt::Display;

pub enum ValidationError {
    BlackList,
    SequentialChar,
    InvalidChar(String),
    MaximumCharLength(String, usize),
    MaximumRepeatedCharLength(String, usize),
    MinimumCharLength(String, usize),
    MinimumRepeatedCharLength(String, usize),
}

impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::BlackList => {
                write!(
                    f,
                    "A senha não pode ser utilizada por estar na lista de senhas proibídas",
                )
            }
            ValidationError::SequentialChar => {
                write!(
                    f,
                    "A senha não pode conter caracteres sequenciais como \"123\", \"abc\" ou especiais como \"#$%\"",
                )
            }
            ValidationError::InvalidChar(value) => {
                write!(
                    f,
                    "A senha não pode conter um dos seguintes caracteres \"{}\"",
                    value
                )
            }
            ValidationError::MaximumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no máximo {} caracter(es) válido(s) para {}",
                value, identifier
            ),
            ValidationError::MaximumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade máxima de caracteres iguais é de {} para {}",
                value, identifier
            ),
            ValidationError::MinimumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no mínimo {} caracter(es) válido(s) para {}",
                value, identifier
            ),
            ValidationError::MinimumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade mínima de caracteres iguais é de {} para {}",
                value, identifier
            ),
        }
    }
}
