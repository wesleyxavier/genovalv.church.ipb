use uuid::Uuid;

use super::AppError;

/// Texto sem espaços nas pontas nem repetidos.
pub fn normalizar(valor: &str) -> String {
    valor.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// CPF com 11 dígitos e dígitos verificadores válidos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cpf(String);

impl Cpf {
    /// Aceita somente dígitos ou a máscara `000.000.000-00`.
    pub fn parse(value: &str) -> Result<Self, AppError> {
        let digits: String = value
            .chars()
            .filter(|c| !matches!(c, '.' | '-' | ' '))
            .collect();
        let nums: Vec<u32> = digits.chars().filter_map(|c| c.to_digit(10)).collect();
        let repetido = nums.windows(2).all(|w| w[0] == w[1]);
        if nums.len() != 11
            || digits.len() != 11
            || repetido
            || !dv_ok(&nums, 9)
            || !dv_ok(&nums, 10)
        {
            return Err(AppError::regra("ERR_CPF_INVALIDO"));
        }
        Ok(Self(digits))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `***.456.789-**`, para listas (design D12).
    pub fn mascarado(&self) -> String {
        format!("***.{}.{}-**", &self.0[3..6], &self.0[6..9])
    }
}

fn dv_ok(nums: &[u32], pos: usize) -> bool {
    let soma: u32 = nums[..pos]
        .iter()
        .enumerate()
        .map(|(i, n)| n * (pos as u32 + 1 - i as u32))
        .sum();
    (soma * 10) % 11 % 10 == nums[pos]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn parse(value: &str) -> Result<Self, AppError> {
        let value = value.trim().to_lowercase();
        let valido = value.len() <= 120
            && !value.contains(char::is_whitespace)
            && value.split_once('@').is_some_and(|(local, dominio)| {
                !local.is_empty()
                    && !dominio.contains('@')
                    && dominio
                        .split_once('.')
                        .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
            });
        if valido {
            Ok(Self(value))
        } else {
            Err(AppError::regra("ERR_EMAIL_INVALIDO"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Dinheiro em centavos, nunca negativo (PRD D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MoneyCentavos(i64);

impl MoneyCentavos {
    /// Maior inteiro exato em JSON/JavaScript.
    const MAX: i64 = 9_007_199_254_740_991;

    pub fn new(value: i64) -> Result<Self, AppError> {
        if (0..=Self::MAX).contains(&value) {
            Ok(Self(value))
        } else {
            Err(AppError::regra("ERR_VALOR_INVALIDO"))
        }
    }

    /// Para lançamentos, que exigem valor maior que zero.
    pub fn positivo(value: i64) -> Result<Self, AppError> {
        if value == 0 {
            return Err(AppError::regra("ERR_VALOR_INVALIDO"));
        }
        Self::new(value)
    }

    pub fn get(self) -> i64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UuidV7(Uuid);

impl UuidV7 {
    /// Exige a forma canônica de 36 caracteres e a versão 7.
    pub fn parse(value: &str) -> Result<Self, AppError> {
        Uuid::try_parse(value)
            .ok()
            .filter(|id| value.len() == 36 && id.get_version_num() == 7)
            .map(Self)
            .ok_or_else(|| AppError::regra("ERR_ID_INVALIDO"))
    }

    pub fn get(self) -> Uuid {
        self.0
    }
}
