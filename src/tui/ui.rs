use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Tabs},
};

use crate::cli::ThemeVariant;
use crate::config::PanelLayout;
use crate::tui::App;

// Tokyo Night colors
const BG_HIGHLIGHT: Color = Color::Rgb(41, 46, 66);
const FG: Color = Color::Rgb(192, 202, 245);
const BLUE: Color = Color::Rgb(122, 162, 247);
const CYAN: Color = Color::Rgb(125, 207, 255);
const MAGENTA: Color = Color::Rgb(187, 154, 247);
const GREEN: Color = Color::Rgb(158, 206, 106);
const YELLOW: Color = Color::Rgb(224, 175, 104);

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Tabs
            Constraint::Min(10),   // Content
            Constraint::Length(3), // Status bar
        ])
        .split(f.area());

    draw_header(f, chunks[0]);
    draw_tabs(f, chunks[1], app.selected_tab);
    draw_content(f, chunks[2], app);
    draw_status_bar(f, chunks[3], app);
}

fn draw_header(f: &mut Frame, area: Rect) {
    let header = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  ╔═╗╦ ╦╔═╗╔═╗╔╦╗  ", Style::default().fg(MAGENTA)),
            Span::styled("╦╔═╔╦╗╔═╗  ", Style::default().fg(BLUE)),
        ]),
        Line::from(vec![
            Span::styled("  ║ ╦╠═╣║ ║╚═╗ ║   ", Style::default().fg(MAGENTA)),
            Span::styled("╠╩╗ ║║║╣   ", Style::default().fg(BLUE)),
        ]),
        Line::from(vec![
            Span::styled("  ╚═╝╩ ╩╚═╝╚═╝ ╩   ", Style::default().fg(MAGENTA)),
            Span::styled("╩ ╩═╩╝╚═╝  ", Style::default().fg(BLUE)),
            Span::styled(
                "KDE Theme",
                Style::default().fg(CYAN).add_modifier(Modifier::ITALIC),
            ),
        ]),
    ])
    .alignment(Alignment::Center);

    f.render_widget(header, area);
}

fn draw_tabs(f: &mut Frame, area: Rect, selected: usize) {
    let titles = vec!["Variant", "Components", "Layout"];
    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(BG_HIGHLIGHT)),
        )
        .select(selected)
        .style(Style::default().fg(FG))
        .highlight_style(Style::default().fg(BLUE).add_modifier(Modifier::BOLD));

    f.render_widget(tabs, area);
}

fn draw_content(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BG_HIGHLIGHT))
        .title(Span::styled(" Configuration ", Style::default().fg(CYAN)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    match app.selected_tab {
        0 => draw_variant_selection(f, inner, app),
        1 => draw_component_selection(f, inner, app),
        2 => draw_layout_selection(f, inner, app),
        _ => {}
    }
}

fn draw_variant_selection(f: &mut Frame, area: Rect, app: &App) {
    // Split into list and color preview
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(area);

    let variants = [
        ("Night", "Classic dark - #1a1b26", ThemeVariant::Night),
        ("Storm", "Deeper dark - #24283b", ThemeVariant::Storm),
        ("Moon", "Softer dark - #222436", ThemeVariant::Moon),
    ];

    let items: Vec<ListItem> = variants
        .iter()
        .enumerate()
        .map(|(i, (name, desc, variant))| {
            let selected = *variant == app.selected_variant;
            let marker = if selected { "●" } else { "○" };
            let style = if i == app.list_state && app.selected_tab == 0 {
                Style::default().fg(BLUE).add_modifier(Modifier::BOLD)
            } else if selected {
                Style::default().fg(GREEN)
            } else {
                Style::default().fg(FG)
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!(" {} ", marker), style),
                Span::styled(format!("{:<8}", name), style.add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!(" {}", desc),
                    Style::default().fg(FG).add_modifier(Modifier::DIM),
                ),
            ]))
        })
        .collect();

    let list = List::new(items);
    f.render_widget(list, chunks[0]);

    // Draw color preview
    draw_color_preview(f, chunks[1], &app.selected_variant);
}

fn draw_color_preview(f: &mut Frame, area: Rect, variant: &ThemeVariant) {
    // Get colors for selected variant
    let (bg, fg, blue, cyan, magenta, green, red, yellow) = match variant {
        ThemeVariant::Night => (
            Color::Rgb(26, 27, 38),    // bg
            Color::Rgb(192, 202, 245), // fg
            Color::Rgb(122, 162, 247), // blue
            Color::Rgb(125, 207, 255), // cyan
            Color::Rgb(187, 154, 247), // magenta
            Color::Rgb(158, 206, 106), // green
            Color::Rgb(247, 118, 142), // red
            Color::Rgb(224, 175, 104), // yellow
        ),
        ThemeVariant::Storm => (
            Color::Rgb(36, 40, 59),
            Color::Rgb(192, 202, 245),
            Color::Rgb(122, 162, 247),
            Color::Rgb(125, 207, 255),
            Color::Rgb(187, 154, 247),
            Color::Rgb(158, 206, 106),
            Color::Rgb(247, 118, 142),
            Color::Rgb(224, 175, 104),
        ),
        ThemeVariant::Moon => (
            Color::Rgb(34, 36, 54),
            Color::Rgb(200, 211, 245),
            Color::Rgb(130, 170, 255),
            Color::Rgb(134, 225, 252),
            Color::Rgb(192, 153, 255),
            Color::Rgb(195, 232, 141),
            Color::Rgb(255, 117, 127),
            Color::Rgb(255, 199, 119),
        ),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BG_HIGHLIGHT))
        .title(Span::styled(" Color Preview ", Style::default().fg(CYAN)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let preview = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  ████ ", Style::default().fg(bg)),
            Span::styled(
                "bg      ",
                Style::default().fg(FG).add_modifier(Modifier::DIM),
            ),
            Span::styled("████ ", Style::default().fg(fg)),
            Span::styled("fg", Style::default().fg(FG).add_modifier(Modifier::DIM)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  ████ ", Style::default().fg(blue)),
            Span::styled(
                "blue    ",
                Style::default().fg(FG).add_modifier(Modifier::DIM),
            ),
            Span::styled("████ ", Style::default().fg(cyan)),
            Span::styled("cyan", Style::default().fg(FG).add_modifier(Modifier::DIM)),
        ]),
        Line::from(vec![
            Span::styled("  ████ ", Style::default().fg(magenta)),
            Span::styled(
                "magenta ",
                Style::default().fg(FG).add_modifier(Modifier::DIM),
            ),
            Span::styled("████ ", Style::default().fg(green)),
            Span::styled("green", Style::default().fg(FG).add_modifier(Modifier::DIM)),
        ]),
        Line::from(vec![
            Span::styled("  ████ ", Style::default().fg(red)),
            Span::styled(
                "red     ",
                Style::default().fg(FG).add_modifier(Modifier::DIM),
            ),
            Span::styled("████ ", Style::default().fg(yellow)),
            Span::styled(
                "yellow",
                Style::default().fg(FG).add_modifier(Modifier::DIM),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Sample text in ", Style::default().fg(fg)),
            Span::styled(
                "accent",
                Style::default().fg(blue).add_modifier(Modifier::BOLD),
            ),
        ]),
    ]);

    f.render_widget(preview, inner);
}

fn draw_component_selection(f: &mut Frame, area: Rect, app: &App) {
    let items: Vec<ListItem> = app
        .component_states
        .iter()
        .enumerate()
        .map(|(i, (component, enabled))| {
            let marker = if *enabled { "☑" } else { "☐" };
            let style = if i == app.list_state && app.selected_tab == 1 {
                Style::default().fg(BLUE).add_modifier(Modifier::BOLD)
            } else if *enabled {
                Style::default().fg(GREEN)
            } else {
                Style::default().fg(FG).add_modifier(Modifier::DIM)
            };

            let root_badge = if component.requires_root() {
                Span::styled(" [root]", Style::default().fg(YELLOW))
            } else {
                Span::raw("")
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!(" {} ", marker), style),
                Span::styled(component.display_name(), style),
                root_badge,
            ]))
        })
        .collect();

    let list = List::new(items);
    f.render_widget(list, area);
}

fn draw_layout_selection(f: &mut Frame, area: Rect, app: &App) {
    let layouts = [
        (
            "Windows Centered",
            "Centered taskbar with Arch start button",
            PanelLayout::WindowsCentered,
        ),
        (
            "GNOME/macOS",
            "Top bar with bottom dock",
            PanelLayout::GnomeMacOS,
        ),
    ];

    let items: Vec<ListItem> = layouts
        .iter()
        .enumerate()
        .map(|(i, (name, desc, layout))| {
            let selected = *layout == app.selected_layout;
            let marker = if selected { "●" } else { "○" };
            let style = if i == app.list_state && app.selected_tab == 2 {
                Style::default().fg(BLUE).add_modifier(Modifier::BOLD)
            } else if selected {
                Style::default().fg(GREEN)
            } else {
                Style::default().fg(FG)
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!(" {} ", marker), style),
                Span::styled(format!("{:<18}", name), style.add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!(" - {}", desc),
                    Style::default().fg(FG).add_modifier(Modifier::DIM),
                ),
            ]))
        })
        .collect();

    let list = List::new(items);
    f.render_widget(list, area);
}

fn draw_status_bar(f: &mut Frame, area: Rect, app: &App) {
    let status_text = if let Some(ref msg) = app.status_message {
        msg.clone()
    } else {
        String::new()
    };

    let help = " [Tab] Switch  [↑↓/jk] Navigate  [Space/Enter] Select  [t] Glass  [i] Install  [a] Apply  [q] Quit ";

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let status = Paragraph::new(status_text)
        .style(Style::default().fg(GREEN))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(BG_HIGHLIGHT)),
        );

    let help_widget = Paragraph::new(help)
        .style(Style::default().fg(FG).add_modifier(Modifier::DIM))
        .alignment(Alignment::Right)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(BG_HIGHLIGHT)),
        );

    f.render_widget(status, chunks[0]);
    f.render_widget(help_widget, chunks[1]);
}
