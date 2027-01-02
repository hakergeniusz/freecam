// The view the frame renders from: the freecam's while it holds the camera,
// the game's own otherwise.
// Copyright (c) 2026-latest hakergeniusz. MIT.
fn freecam_camera(
    game: &mut crate::game::Game<'_>,
) -> core::ops::ControlFlow<Option<(glam::DVec3, f32, f32)>> {
    fn on(game: &crate::game::Game<'_>) -> bool {
        game.setting(freecam::ID, "enabled")
            .is_none_or(|value| value.trim() != "false")
    }
    if !on(game) {
        return core::ops::ControlFlow::Continue(());
    }
    match freecam::smooth_view() {
        Some(([x, y, z], yaw, pitch)) => {
            // Breaking here skips the game's own `Camera.update`, so its camera is
            // placed by hand: `detached` is what draws the player's own body.
            game.view.set_rotation(yaw, pitch);
            game.view.position = [x, y, z];
            game.view.detached = true;
            core::ops::ControlFlow::Break(Some((glam::DVec3::new(x, y, z), yaw, pitch)))
        }
        None => core::ops::ControlFlow::Continue(()),
    }
}
