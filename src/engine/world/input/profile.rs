// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::atomic::{AtomicU32, Ordering},
};
use winit::{event::MouseButton, keyboard::KeyCode};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub(super) enum Binding {
    Key(KeyCode),
    Mouse(MouseButton),
    Pad(gilrs::Button),
    Motion,
    WheelLines,
    WheelPixels,
    LeftStick,
    RightStick,
}

impl Binding {
    fn parse(token: &str) -> Option<Self> {
        let (source, name) = token.split_once('.')?;
        let name = serde::de::value::StrDeserializer::<serde::de::value::Error>::new(name);
        match token {
            "mouse.motion" => Some(Self::Motion),
            "mouse.wheel_lines" => Some(Self::WheelLines),
            "mouse.wheel_pixels" => Some(Self::WheelPixels),
            "pad.LeftStick" => Some(Self::LeftStick),
            "pad.RightStick" => Some(Self::RightStick),
            _ => match source {
                "key" => KeyCode::deserialize(name).ok().map(Self::Key),
                "mouse" => MouseButton::deserialize(name).ok().map(Self::Mouse),
                "pad" => gilrs::Button::deserialize(name).ok().map(Self::Pad),
                _ => None,
            },
        }
    }

    fn kind(self) -> Kind {
        match self {
            Self::Motion | Self::WheelLines | Self::WheelPixels => Kind::Delta2,
            Self::LeftStick | Self::RightStick => Kind::Axis2,
            _ => Kind::Button,
        }
    }
}

#[derive(Deserialize, Debug, Copy, Clone, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Button,
    Axis2,
    Delta2,
}

#[derive(Deserialize)]
struct Definition {
    name: String,
    #[serde(rename = "type")]
    kind: Kind,
    bindings: Vec<String>,
}

#[derive(Deserialize)]
struct ProfileFile {
    actions: Vec<Definition>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(super) struct Index {
    pub schema: u32,
    pub slot: u32,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct ButtonAction(pub(super) Index);
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Axis2Action(pub(super) Index);
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Delta2Action(pub(super) Index);

#[derive(Debug)]
pub struct ActionProfile {
    pub(super) id: u32,
    names: HashMap<String, (Kind, Index)>,
    pub(super) bindings: HashMap<Binding, Vec<Index>>,
    pub(super) buttons: usize,
    pub(super) axes: usize,
    pub(super) deltas: usize,
}

impl Default for ActionProfile {
    fn default() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            names: Default::default(),
            bindings: Default::default(),
            buttons: 0,
            axes: 0,
            deltas: 0,
        }
    }
}

impl ActionProfile {
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let file: ProfileFile = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let mut profile = Self::default();
        for action in file.actions {
            if action.name.trim().is_empty() || profile.names.contains_key(&action.name) {
                return Err(format!("empty or duplicate action name {:?}", action.name));
            }
            let count = match action.kind {
                Kind::Button => &mut profile.buttons,
                Kind::Axis2 => &mut profile.axes,
                Kind::Delta2 => &mut profile.deltas,
            };
            let index = Index {
                schema: profile.id,
                slot: *count as u32,
            };
            *count += 1;
            for token in action.bindings {
                let binding = Binding::parse(&token)
                    .filter(|b| b.kind() == action.kind)
                    .ok_or_else(|| {
                        format!(
                            "action '{}': invalid {:?} binding '{token}'",
                            action.name, action.kind
                        )
                    })?;
                let targets = profile.bindings.entry(binding).or_default();
                if targets.last() == Some(&index) {
                    return Err(format!(
                        "action '{}': duplicate binding '{token}'",
                        action.name
                    ));
                }
                targets.push(index);
            }
            profile.names.insert(action.name, (action.kind, index));
        }
        Ok(profile)
    }

    fn require(&self, name: &str, kind: Kind) -> Result<Index, String> {
        match self.names.get(name) {
            Some((actual, index)) if *actual == kind => Ok(*index),
            Some((actual, _)) => Err(format!(
                "action '{name}': expected {kind:?}, found {actual:?}"
            )),
            None => Err(format!("missing required {kind:?} action '{name}'")),
        }
    }
    pub fn require_button(&self, name: &str) -> Result<ButtonAction, String> {
        self.require(name, Kind::Button).map(ButtonAction)
    }
    pub fn require_axis2(&self, name: &str) -> Result<Axis2Action, String> {
        self.require(name, Kind::Axis2).map(Axis2Action)
    }
    pub fn require_delta2(&self, name: &str) -> Result<Delta2Action, String> {
        self.require(name, Kind::Delta2).map(Delta2Action)
    }
}
