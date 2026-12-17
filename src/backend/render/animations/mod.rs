//! Animation timing helpers used by the compositor.
//!
//! `spring` drives the workspace gesture-end transition:
//! [`SpringParams`](spring::SpringParams) / [`Spring`](spring::Spring) are
//! created in `shell::WorkspaceDelta::new_gesture_end`, evaluated per frame in
//! `shell::focus::order`, and their `duration()` ends the transition in
//! `shell::refresh`. `Shell::animations_going` keeps the render loop scheduling
//! frames (`lib.rs` event loop) while the gesture spring (or fixed-duration
//! zoom/tiling/floating/tab animations) is still running.
//!
//! Zoom (`shell/zoom.rs`) and window geometry transitions use fixed
//! `ANIMATION_DURATION` keyframes rather than the spring solver.

pub mod spring;
