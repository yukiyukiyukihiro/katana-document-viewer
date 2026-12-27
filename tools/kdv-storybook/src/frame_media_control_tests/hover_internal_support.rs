use super::{Canvas, InternalControlHit, MediaControlFrameSupport};

pub(super) fn assert_internal_control_commands(hits: &[InternalControlHit]) {
    assert_eq!(
        [
            "pan-up",
            "zoom-in",
            "pan-left",
            "reset-view",
            "pan-right",
            "trackpad-help",
            "pan-down",
            "zoom-out"
        ],
        hits.iter()
            .map(|hit| hit.command.as_str())
            .collect::<Vec<_>>()
            .as_slice(),
        "diagram internal controls must keep the full KatanA control set"
    );
}

pub(super) fn assert_internal_hover_borders(
    scene: &crate::preview::PreviewScene,
    dark: bool,
    sidebar: &Canvas,
    normal: &Canvas,
    hover_border: u32,
    normal_count: usize,
    hits: Vec<InternalControlHit>,
) -> Result<(), Box<dyn std::error::Error>> {
    for action_hit in hits {
        let hovered = MediaControlFrameSupport::render_scene_with_action_hover_and_sidebar(
            scene,
            dark,
            Some(&action_hit.node_id),
            sidebar,
        );
        let left = super::super::support::FRAME_PREVIEW_LEFT + action_hit.host_x;
        let top = super::super::support::FRAME_PREVIEW_TOP + action_hit.host_y;
        super::assert_hover_border_within_hit(
            normal,
            &hovered,
            (
                left,
                top,
                left + action_hit.host_width,
                top + action_hit.host_height,
            ),
            hover_border,
            normal_count,
            action_hit.command.as_str(),
        )?;
    }
    Ok(())
}
