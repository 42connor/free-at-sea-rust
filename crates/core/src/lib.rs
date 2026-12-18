//! The whole of the game's rules: the world, what is built on it, the body, the boats, the life and the story. Nothing
//! here draws, makes a sound or touches a page; all of it runs, and is tested, anywhere.
//!
//! Units: metres, seconds, radians. y is up, the still sea is y = 0, north is -z. A heading (`yaw`) of 0 looks along
//! +x and turns toward +z. (The TypeScript game counted in units of 12 m: multiply its lengths and speeds by 12.)
#[macro_use]
pub mod ids;
pub mod math;
pub mod noise;
pub mod items;
pub mod clock;
pub mod weather;
pub mod swell;
pub mod seas;
pub mod land;
pub mod solid;
pub mod kit;
pub mod body;
pub mod vessel;
pub mod life;
pub mod myth;
pub mod village;
pub mod progress;
pub mod input;
pub mod event;
pub mod view;
pub mod game;
pub mod make;
pub mod fight;
pub mod fire;
pub mod command;
pub mod enchant;
pub mod boss;
pub use glam::{Mat4, Quat, Vec2, Vec3, Vec3Swizzles, vec2, vec3};
