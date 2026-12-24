//! Editor-only links. A definition always produces ordinary rules and components.
//! Matching and change planning are read-only. Only a command publishes a plan.
mod fields;
mod lifecycle;
pub(crate) use lifecycle::FlagEdit;
mod discovery;
mod document;
mod model;
mod plan;
mod review;
mod transaction;

pub(crate) use discovery::{scan, Scan};
pub(crate) use document::{Session, FILE};
pub(crate) use fields::{Parameter, Value};
pub(crate) use plan::{preview, Edit, Impact, Proposal};
pub(crate) use transaction::Command;

use super::{
    behavior::{Blueprint, Grid, Placement},
    rule_links::Links,
};
use crate::{
    project::{files, Project},
    ui::EditorUI,
};
use anyhow::{bail, ensure, Context, Result};
pub(crate) use model::{Definition, Instance, Library};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use toki_core::{
    entity::{EntityId, PickupDef},
    rules::{Rule, RuleAction, RuleIntSource, RuleSet},
    Scene,
};

pub(crate) fn grid(project: &Project, scene: &Scene) -> Result<Grid> {
    let map = scene.maps.first().context("Choose a room with a map")?;
    let relative = toki_core::project_assets::tilemap_file_path(Path::new(""), map);
    let path = files::checked_path(&project.path, &relative)?;
    let map = toki_core::assets::tilemap::TileMap::load_from_file(path)?;
    let grid = Grid::from(&map);
    grid.validate().map_err(anyhow::Error::msg)?;
    Ok(grid)
}
