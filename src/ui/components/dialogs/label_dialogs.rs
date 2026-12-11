use super::common::{self, shortcuts};
use crate::theme::Theme;
use crate::ui::layout::LayoutManager;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    widgets::Clear,
    Frame,
};

pub fn render_label_dialog(
    f: &mut Frame,
    area: Rect,
    input_buffer: &str,
    cursor_position: usize,
    is_editing: bool,
    theme: &Theme,
) {
    let dialog_area = LayoutManager::centered_rect_lines(65, 9, area);
    f.render_widget(Clear, dialog_area);

    let title = if is_editing { "Edit Label" } else { "New Label" };
    let main_block = common::create_dialog_block(title, theme.info);

    // Create layout for content
    let inner_area = main_block.inner(dialog_area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Label name input field (borders + content)
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // Instructions
        ])
        .split(inner_area);

    // Instructions based on mode
    let action = if is_editing {
        ("Enter", theme.success, " Save Label")
    } else {
        ("Enter", theme.success, " Create Label")
    };

    let instructions = [action, shortcuts::separator(theme), shortcuts::esc_cancel(theme)];
    let instructions_paragraph = common::create_instructions_paragraph(&instructions, theme);

    // Render all components
    f.render_widget(main_block, dialog_area);
    common::render_input_field(f, chunks[0], input_buffer, cursor_position, "Label Name", theme);
    f.render_widget(instructions_paragraph, chunks[2]);
}
