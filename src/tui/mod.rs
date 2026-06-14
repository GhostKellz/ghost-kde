mod ui;

use color_eyre::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;

use crate::cli::ThemeVariant;
use crate::config::PanelLayout;
use crate::installer;
use crate::theme::Component;

pub struct App {
    pub running: bool,
    pub selected_tab: usize,
    pub selected_variant: ThemeVariant,
    pub selected_layout: PanelLayout,
    pub component_states: Vec<(Component, bool)>,
    pub list_state: usize,
    pub installing: bool,
    pub status_message: Option<String>,
    pub translucent: bool,
    pub opacity: u8,
}

impl App {
    pub fn new() -> Result<Self> {
        let component_states: Vec<(Component, bool)> =
            Component::all().iter().map(|c| (*c, true)).collect();

        let config = crate::config::Config::load().unwrap_or_default();

        Ok(Self {
            running: true,
            selected_tab: 0,
            selected_variant: ThemeVariant::Night,
            selected_layout: PanelLayout::WindowsCentered,
            component_states,
            list_state: 0,
            installing: false,
            status_message: None,
            translucent: config.translucent,
            opacity: config.opacity,
        })
    }

    pub fn run(&mut self) -> Result<()> {
        // Setup terminal
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        // Run main loop
        let result = self.main_loop(&mut terminal);

        // Restore terminal
        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        terminal.show_cursor()?;

        result
    }

    fn main_loop(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        while self.running {
            terminal.draw(|f| ui::draw(f, self))?;

            if event::poll(std::time::Duration::from_millis(100))?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                self.handle_key(key.code);
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,

            // Tab navigation
            KeyCode::Tab => {
                self.selected_tab = (self.selected_tab + 1) % 3;
                self.list_state = 0;
            }
            KeyCode::BackTab => {
                self.selected_tab = if self.selected_tab == 0 {
                    2
                } else {
                    self.selected_tab - 1
                };
                self.list_state = 0;
            }

            // List navigation
            KeyCode::Up | KeyCode::Char('k') => {
                let max = self.current_list_len();
                if max > 0 {
                    self.list_state = if self.list_state == 0 {
                        max - 1
                    } else {
                        self.list_state - 1
                    };
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let max = self.current_list_len();
                if max > 0 {
                    self.list_state = (self.list_state + 1) % max;
                }
            }

            // Selection
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.toggle_selection();
            }

            // Variant shortcuts
            KeyCode::Char('1') => self.selected_variant = ThemeVariant::Night,
            KeyCode::Char('2') => self.selected_variant = ThemeVariant::Storm,
            KeyCode::Char('3') => self.selected_variant = ThemeVariant::Moon,

            // Toggle translucent "glass" effect
            KeyCode::Char('t') => {
                self.translucent = !self.translucent;
                self.status_message = Some(if self.translucent {
                    format!("Glass effect ON ({}% opacity)", self.opacity)
                } else {
                    "Glass effect OFF".to_string()
                });
            }

            // Install
            KeyCode::Char('i') => self.start_install(),

            // Apply theme
            KeyCode::Char('a') => self.apply_theme(),

            _ => {}
        }
    }

    fn current_list_len(&self) -> usize {
        match self.selected_tab {
            0 => 3, // Variants
            1 => self.component_states.len(),
            2 => 2, // Layouts
            _ => 0,
        }
    }

    fn toggle_selection(&mut self) {
        match self.selected_tab {
            0 => {
                // Variants
                self.selected_variant = match self.list_state {
                    0 => ThemeVariant::Night,
                    1 => ThemeVariant::Storm,
                    2 => ThemeVariant::Moon,
                    _ => self.selected_variant,
                };
            }
            1 => {
                // Components
                if let Some((_, enabled)) = self.component_states.get_mut(self.list_state) {
                    *enabled = !*enabled;
                }
            }
            2 => {
                // Layouts
                self.selected_layout = match self.list_state {
                    0 => PanelLayout::WindowsCentered,
                    1 => PanelLayout::GnomeMacOS,
                    _ => self.selected_layout,
                };
            }
            _ => {}
        }
    }

    fn start_install(&mut self) {
        self.installing = true;
        self.status_message = Some("Installing selected components...".to_string());

        // Get enabled components
        let enabled: Vec<_> = self
            .component_states
            .iter()
            .filter(|(_, e)| *e)
            .map(|(c, _)| c.name())
            .collect();

        if enabled.is_empty() {
            self.status_message = Some("No components selected!".to_string());
            self.installing = false;
            return;
        }

        let mut success_count = 0;
        let mut fail_count = 0;

        // Install each selected component
        for component_name in &enabled {
            match installer::install(
                &self.selected_variant,
                Some(component_name),
                self.translucent,
                self.opacity,
            ) {
                Ok(_) => success_count += 1,
                Err(_) => fail_count += 1,
            }
        }

        if fail_count == 0 {
            self.status_message = Some(format!(
                "Installed {} components! Press 'a' to apply theme.",
                success_count
            ));
        } else {
            self.status_message = Some(format!(
                "Installed {}/{} components ({} failed)",
                success_count,
                success_count + fail_count,
                fail_count
            ));
        }

        self.installing = false;
    }

    fn apply_theme(&mut self) {
        self.status_message = Some("Applying theme...".to_string());

        match installer::apply(&self.selected_variant, self.translucent, self.opacity) {
            Ok(_) => {
                self.status_message = Some(format!(
                    "Theme {} applied! Log out to see all changes.",
                    self.selected_variant
                ));
            }
            Err(e) => {
                self.status_message = Some(format!("Apply failed: {}", e));
            }
        }
    }
}
