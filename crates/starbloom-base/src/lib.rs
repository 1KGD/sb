use std::{
    fmt::Debug,
    ops::{Deref, DerefMut},
};

use bevy_ecs::prelude::*;
use const_format::concatcp;
use egor::math::*;

pub mod consts;

#[cfg(feature = "client")]
mod render;

/// Determine if it is running on a phone in a wasm environment.
#[cfg(feature = "web")]
pub fn is_mobile_user_agent() -> bool {
    let user_agent = web_sys::window().and_then(|win| win.navigator().user_agent().ok());

    match user_agent {
        Some(ua) => {
            let ua_lower = ua.to_lowercase();
            ua_lower.contains("mobi")
                || ua_lower.contains("android")
                || ua_lower.contains("iphone")
                || ua_lower.contains("ipad")
        }
        None => false,
    }
}

pub const VERSION: &'static str = concatcp!(
    env!("CARGO_PKG_VERSION"),
    if cfg!(debug_assertions) { " DEV" } else { "" }
);

/// With the power of macro spaghetti and obscure std stuff, this constant is `true` if it is determined to be running on a phone (either as a native app or in a browser)
#[allow(unreachable_code)] // The things we do for the sake of berevety...
pub static IS_MOBILE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
    #[cfg(target_os = "android")]
    return true;
    #[cfg(feature = "web")]
    return is_mobile_user_agent();
    false
});

/// The plugin only exists on the client
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ClientPlugin;

/// The plugin only exists on the server
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ServerPlugin;

/// The plugin exists on both the client and the server
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SharedPlugin;

impl PluginScope for ClientPlugin {}
impl PluginScope for ServerPlugin {}
impl PluginScope for SharedPlugin {}

pub trait PluginScope: Clone + Copy + PartialEq + Debug {}

/// This is starting to look suspiciously like Bevy.
pub trait Plugin<S: PluginScope> {
    fn create(&self, world: &mut World, schedule: &mut Schedule);
}

/// A utility component for anything in the ECS that has a "location".
#[derive(Default, Component)]
pub struct Position(Vec2);

impl Deref for Position {
    type Target = Vec2;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Position {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Debug for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl AsRef<Vec2> for Position {
    #[inline]
    fn as_ref(&self) -> &Vec2 {
        self.deref()
    }
}

impl From<Position> for Vec2 {
    #[inline]
    fn from(value: Position) -> Self {
        *value
    }
}

impl From<Vec2> for Position {
    #[inline]
    fn from(value: Vec2) -> Self {
        Self(value)
    }
}
