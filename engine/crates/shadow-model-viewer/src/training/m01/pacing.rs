//! Keep the Intel Mac renderer from submitting several frames in bursts
//! and then stalling the camera while Metal catches up.
use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        render_resource::PollType,
        renderer::{RenderDevice, RenderQueue},
    },
};
use std::time::Duration;

#[derive(Resource, Default)]
struct InFlight(Option<PollType>);

fn pace(device: Res<RenderDevice>, queue: Res<RenderQueue>, mut pending: ResMut<InFlight>) {
    // Bevy owns the submission indices for its passes. An empty submission
    // gives us a marker after the whole frame. Wait only for the *previous*
    // marker so this frame can execute while the CPU prepares the next one.
    let marker = PollType::Wait {
        submission_index: Some(queue.submit([])),
        timeout: Some(Duration::from_millis(50)),
    };
    if let Some(previous) = pending.0.replace(marker) {
        // This is a latency budget. A timeout must never block the next
        // update or trigger a second wait. Bevy handles device loss.
        let _ = device.poll(previous);
    }
}

pub(super) fn install(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .add_systems(RenderStartup, |mut commands: Commands| {
                // Submission indices belong to a single device.
                commands.insert_resource(InFlight::default());
            })
            .add_systems(Render, pace.in_set(RenderSystems::Cleanup));
    }
}
