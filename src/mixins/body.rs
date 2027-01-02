// The player's own body in view: hidden while the freecam holds the camera
// and the setting asks, or while the camera is inside the body.
// Copyright (c) 2026-latest hakergeniusz. MIT.
fn freecam_body(game: &crate::game::Game<'_>) -> core::ops::ControlFlow<bool> {
    fn on(game: &crate::game::Game<'_>) -> bool {
        game.setting(freecam::ID, "enabled")
            .is_none_or(|value| value.trim() != "false")
    }
    let inside = || {
        freecam::is_active()
            && game.player.as_ref().is_some_and(|p| {
                freecam::inside_body(
                    game.view.position,
                    [p.position.x, p.position.y, p.position.z],
                    f64::from(p.dimensions.width),
                    f64::from(p.dimensions.height),
                )
            })
    };
    if on(game) && (freecam::hides_player() || inside()) {
        core::ops::ControlFlow::Break(false)
    } else {
        core::ops::ControlFlow::Continue(())
    }
}
