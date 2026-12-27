use super::*;
use crate::layout::FrameLayout;
use crate::sidebar::StorybookSidebar;

impl StorybookSidebar {
    pub(crate) fn fixture_hit_target_for_item_id(
        fixtures: &[StorybookFixture],
        selected_index: usize,
        state: &FileTreeState,
        item_id: &str,
        height: usize,
        scroll: StorybookSidebarScroll,
    ) -> Option<StorybookSidebarCanvasPoint> {
        let tree_height = StorybookSidebar::split_height(height);
        let tree = StorybookSidebar::file_tree(
            fixtures,
            selected_index,
            state,
            FrameLayout::sidebar_content_width(),
            tree_height,
            scroll.tree_y,
        );
        host_action_hit(
            tree.root(),
            FrameLayout::sidebar_content_width(),
            tree_height,
            true,
            |plan| file_tree_plan_matches(plan, item_id),
        )
        .map(|hit| StorybookSidebarCanvasPoint::from_host_action_hit(&hit))
    }

    pub(crate) fn fixture_canvas_point_for_item_id(
        request: StorybookFileTreeItemPointRequest<'_>,
    ) -> Option<StorybookSidebarCanvasPoint> {
        Self::fixture_hit_target_for_item_id(
            request.fixtures,
            request.selected_index,
            request.state,
            request.item_id,
            request.height,
            request.scroll,
        )
    }

    pub(crate) fn settings_field_hit_target(
        request: StorybookSettingsFieldHitRequest<'_>,
    ) -> Option<StorybookSettingsHitTarget> {
        let top_height = StorybookSidebar::split_height(request.height);
        let settings_height = request.height.saturating_sub(top_height);
        let (list, tree) = Self::field_settings_tree(&request, settings_height);
        host_action_hit_with_origin(
            tree.root(),
            request.width,
            settings_height,
            top_height,
            request.dark,
            |plan| {
                matches!(
                    list.action_from_host_plan(plan),
                    Some(SettingsListAction::UpdateField { ref field_id, .. })
                        if field_id == request.field_id
                )
            },
        )
        .and_then(|hit| {
            list.action_from_host_plan(&hit.action)
                .map(|action| StorybookSettingsHitTarget::from_host_action_hit(&hit, action))
        })
    }

    fn field_settings_tree(
        request: &StorybookSettingsFieldHitRequest<'_>,
        settings_height: usize,
    ) -> (
        katana_ui_core::molecule::SettingsList,
        katana_ui_core::render_model::UiTree,
    ) {
        let list = sidebar_settings::SettingsPanel::settings_list(
            request.scene,
            request.dark,
            request.interaction,
            request.typography,
            request.settings_state,
            request.width,
            settings_height,
        );
        let tree = StorybookSidebar::settings_list_tree(
            &list,
            request.width,
            settings_height,
            request.scroll.settings_y,
        );
        (list, tree)
    }

    pub(crate) fn settings_field_canvas_point(
        request: StorybookSettingsFieldHitRequest<'_>,
    ) -> Option<StorybookSidebarCanvasPoint> {
        Self::settings_field_hit_target(request)
            .map(|target| StorybookSidebarCanvasPoint::from_settings_target(&target))
    }
}
