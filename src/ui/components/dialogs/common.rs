use super::text_edit;
use crate::theme::Theme;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

/// Creates a styled main dialog block
pub fn create_dialog_block<'a>(title: &'a str, theme_color: Color) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(title)
        .title_style(Style::default().fg(theme_color).add_modifier(Modifier::BOLD))
        .style(Style::default().fg(theme_color))
}

/// Renders a single-line input field into `area` and leaves the terminal cursor on it.
///
/// The text scrolls horizontally so the cursor stays inside the field: a value longer than the
/// field would otherwise run under the right border, hiding what is being typed.
pub fn render_input_field(
    f: &mut Frame,
    area: Rect,
    input_buffer: &str,
    cursor_position: usize,
    field_title: &str,
    theme: &Theme,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(format!(" {} ", field_title))
        .title_style(Style::default().fg(theme.text))
        .style(Style::default().fg(theme.border_dim));

    let (scroll, column) = text_edit::h_window(cursor_position, usize::from(area.width.saturating_sub(2)));
    f.render_widget(
        Paragraph::new(input_buffer)
            .block(block)
            .scroll((0, scroll as u16))
            .style(Style::default().fg(theme.text)),
        area,
    );
    f.set_cursor_position((area.x + 1 + column as u16, area.y + 1));
}

/// Creates a selection field block (read-only display with title)
pub fn create_selection_paragraph(value: String, field_title: &str, theme: &Theme) -> Paragraph<'static> {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(format!(" {} ", field_title))
        .title_style(Style::default().fg(theme.text))
        .style(Style::default().fg(theme.border_dim));

    Paragraph::new(value).block(block).style(Style::default().fg(theme.text))
}

/// Instruction shortcut definition: (key, color, description)
pub type InstructionShortcut = (&'static str, Color, &'static str);

/// Creates a paragraph with color-coded instruction shortcuts
pub fn create_instructions_paragraph<'a>(instructions: &[InstructionShortcut], theme: &Theme) -> Paragraph<'a> {
    let mut instruction_text = Vec::new();
    for (key, color, desc) in instructions {
        instruction_text.push(Span::styled(
            *key,
            Style::default().fg(*color).add_modifier(Modifier::BOLD),
        ));
        instruction_text.push(Span::styled(*desc, Style::default().fg(theme.border_dim)));
    }

    Paragraph::new(Line::from(instruction_text)).alignment(Alignment::Center)
}

/// Common instruction shortcuts used across dialogs
pub mod shortcuts {
    use super::*;

    pub fn separator(theme: &Theme) -> InstructionShortcut {
        (" • ", theme.border_dim, "")
    }

    pub fn esc_cancel(theme: &Theme) -> InstructionShortcut {
        ("Esc", theme.danger, " Cancel")
    }

    pub fn tab_select(theme: &Theme) -> InstructionShortcut {
        ("Tab", theme.info, " Select")
    }
}
