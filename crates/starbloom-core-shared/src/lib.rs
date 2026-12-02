/// Re-exports all the level 0 crates that are client-server agnostic.

pub mod prelude {
    pub extern crate bevy_ecs;
    pub use bevy_ecs::prelude::*;
    pub use egor::math::*;
    pub use log::*;
    pub use starbloom_base::*;
    pub use starbloom_derive::*;
    pub use starbloom_states::*;
}
