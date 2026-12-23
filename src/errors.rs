//! Ошибки мастерской.

#[allow(unused_imports)]
use crate::*;

/// Всё, что может пойти не так в мастерской. Текст ошибки даёт `Display`.
#[derive(Debug, Clone, PartialEq)]
pub enum ForgeError {
    /// Команда, которой мастерская не знает: вся строка целиком.
    Unknown(String),
    /// На месте числа стоит что-то другое.
    NotANumber(String),
    NotEnoughCoal {
        have: u32,
        need: u32,
    },
    TooMuchCoal,
    ColdForge {
        need: u32,
        heat: u32,
    },
    AnvilBusy(u32),
    EmptyAnvil,
    NoRecipient,
    NotForgeable(u32),
    BadName,
    WrongStep {
        action: String,
        state: String,
    },
    StoreFull(String),
    NotEnough {
        material: String,
        have: u32,
        need: u32,
    },
    OrderSize,
    AnvilTaken,
    OrderFailed {
        item: u32,
    },
    NoPrice(String),
    BadSave,
}

impl std::fmt::Display for ForgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ForgeError::Unknown(line) => write!(f, "не понимаю: {line}"),
            ForgeError::NotANumber(text) => write!(f, "не число: {text}"),
            ForgeError::NotEnoughCoal { have, need } => {
                write!(f, "не хватает угля: есть {have}, нужно {need}")
            }
            ForgeError::TooMuchCoal => write!(f, "столько угля у горна не поместится"),
            ForgeError::ColdForge { need, heat } => {
                write!(f, "горн холоден: нужно {need}°, сейчас {heat}°")
            }
            ForgeError::AnvilBusy(mark) => write!(f, "на наковальне уже слиток №{mark}"),
            ForgeError::EmptyAnvil => write!(f, "на наковальне пусто"),
            ForgeError::NoRecipient => write!(f, "кому отдать?"),
            ForgeError::NotForgeable(heat) => write!(f, "металл не куётся при {heat}°"),
            ForgeError::BadName => write!(f, "плохое имя изделия"),
            ForgeError::WrongStep { action, state } => write!(f, "нельзя {action}: {state}"),
            ForgeError::StoreFull(material) => write!(f, "склад не примет столько: {material}"),
            ForgeError::NotEnough {
                material,
                have,
                need,
            } => write!(f, "не хватает: {material} {have} из {need}"),
            ForgeError::OrderSize => write!(f, "заказ: от 1 до {MAX_ORDER} штук"),
            ForgeError::AnvilTaken => write!(f, "заказ: наковальня занята"),
            ForgeError::OrderFailed { item } => {
                write!(f, "заказ сорван на изделии №{item}: не хватает угля")
            }
            ForgeError::NoPrice(name) => write!(f, "не знаю цену: {name}"),
            ForgeError::BadSave => write!(f, "плохое сохранение"),
        }
    }
}
