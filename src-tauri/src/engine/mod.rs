//! Engines sind eigene Prozesse. Features kennen nur `Adapter`, nie ein konkretes Programm.

pub mod chat;
mod job;
mod llama;
pub mod manager;

use crate::error::{AppError, Result};
use crate::models::{Format, Kind};
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// Wirkt beim Laden.
    Load,
    /// Wirkt bei jeder Erzeugung.
    Generate,
}

/// Beschreibt ein Eingabefeld. Die UI baut ihre Formulare daraus,
/// Beschriftungen stehen dort unter `param.<key>`.
#[derive(Debug, Clone, Serialize)]
pub struct Param {
    pub key: &'static str,
    pub scope: Scope,
    pub number: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub expert: bool,
}

pub struct Launch<'a> {
    pub exe: &'a Path,
    pub model: &'a Path,
    pub params: &'a Map<String, Value>,
    pub port: u16,
    pub key: &'a str,
}

pub trait Adapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn kinds(&self) -> &'static [Kind];
    fn formats(&self) -> &'static [Format];
    fn params(&self) -> Vec<Param>;
    fn command(&self, launch: &Launch) -> Result<Command>;
    /// Antwortet mit 200, sobald das Modell bereit ist.
    fn health_path(&self) -> &'static str;
}

#[derive(Serialize)]
pub struct AdapterInfo {
    id: &'static str,
    kinds: &'static [Kind],
    formats: &'static [Format],
    params: Vec<Param>,
}

const ADAPTERS: &[&dyn Adapter] = &[&llama::Llama];

pub fn describe() -> Vec<AdapterInfo> {
    ADAPTERS
        .iter()
        .map(|a| AdapterInfo {
            id: a.id(),
            kinds: a.kinds(),
            formats: a.formats(),
            params: a.params(),
        })
        .collect()
}

pub fn by_id(id: &str) -> Result<&'static dyn Adapter> {
    ADAPTERS
        .iter()
        .find(|a| a.id() == id)
        .copied()
        .ok_or_else(|| AppError::new("unknown_adapter", id))
}

pub fn adapter_for(kind: Kind, format: Format) -> Result<&'static dyn Adapter> {
    ADAPTERS
        .iter()
        .find(|a| a.kinds().contains(&kind) && a.formats().contains(&format))
        .copied()
        .ok_or_else(|| AppError::new("no_adapter", format!("{kind:?} / {format:?}")))
}
