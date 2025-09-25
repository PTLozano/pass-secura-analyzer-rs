use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum ValidationError {
    BlackList,
    SequentialChar,
    InvalidChar(String),
    MaximumCharLength(u16),
    MinimumCharLength(u16),
    ComplexityMaximumCharLength(String, u16),
    ComplexityMaximumRepeatedCharLength(String, u16),
    ComplexityMinimumCharLength(String, u16),
    ComplexityMinimumRepeatedCharLength(String, u16),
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
                    "A senha não pode conter um ou mais dos seguintes caracteres \"{}\"",
                    value
                )
            }
            ValidationError::MaximumCharLength(value) => {
                write!(f, "A senha deve conter no máximo {} caracter(es)", value)
            }
            ValidationError::MinimumCharLength(value) => {
                write!(f, "A senha deve conter no mínimo {} caracter(es)", value)
            }
            ValidationError::ComplexityMaximumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no máximo {} caracter(es) para {}",
                value, identifier
            ),
            ValidationError::ComplexityMaximumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade máxima de caracteres iguais é de {} para {}",
                value, identifier
            ),
            ValidationError::ComplexityMinimumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no mínimo {} caracter(es) para {}",
                value, identifier
            ),
            ValidationError::ComplexityMinimumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade mínima de caracteres iguais é de {} para {}",
                value, identifier
            ),
        }
    }
}
