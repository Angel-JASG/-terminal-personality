mod app;
mod cli;
mod content;
mod effects;
mod input;
mod quiz;
mod ui;
mod utils;

use std::{
    error::Error,
    io, process,
    time::{Duration, Instant},
};

use crossterm::{
    cursor::Show,
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{app::App, cli::Command, content::language::Language, input::Input};

const HELP: &str = "\
terminal-personality — a satirical personality test for developers

USAGE:
    terminal-personality [OPTIONS]

OPTIONS:
    -h, --help          Print this help and exit
    -V, --version       Print the version and exit
        --lang <en|es>  Start in English or Spanish (default: from locale)
        --list-questions
                        List questions as JSON (requires --json)
        --answers <a=b,...>
                        Answer by id (requires --json or --save)
        --json          Emit machine-readable output
        --save <path>   Save the Markdown report (with --answers)

Press Enter to begin, arrows or j/k to navigate, l to switch language, q to quit.";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned());
    let command = match cli::parse(arguments, cli::environment_language()) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(2);
        }
    };
    match command {
        Command::Help => {
            println!("{HELP}");
            Ok(())
        }
        Command::Version => {
            println!("terminal-personality {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Headless(command) => match cli::run_headless(command) {
            Ok(()) => Ok(()),
            Err(error) => {
                eprintln!("error: {error}");
                process::exit(2);
            }
        },
        Command::Tui(language) => run_tui(language),
    }
}

fn run_tui(language: Language) -> Result<(), Box<dyn Error>> {
    install_panic_hook();
    let mut terminal = TerminalSession::start()?;
    let mut app = App::with_language(language);

    let mut dirty = true;
    let mut last_frame = Instant::now();
    while !app.should_quit() {
        if dirty {
            let delta = last_frame.elapsed();
            terminal
                .terminal
                .draw(|frame| ui::draw(frame, &mut app, delta))?;
            last_frame = Instant::now();
            dirty = false;
        }

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) => {
                    if let Some(action) = Input::from_key(key) {
                        app.handle(action);
                        dirty = true;
                    }
                }
                Event::Resize(..) => dirty = true,
                _ => {}
            }
        }

        if app.tick() {
            dirty = true;
        }
        if app.is_animating() {
            dirty = true;
        }
    }

    Ok(())
}

fn install_panic_hook() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        original(info);
    }));
}

struct TerminalSession {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl TerminalSession {
    fn start() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(error) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(error);
        }
        let backend = CrosstermBackend::new(stdout);
        match Terminal::new(backend) {
            Ok(terminal) => Ok(Self { terminal }),
            Err(error) => {
                let _ = disable_raw_mode();
                let _ = execute!(io::stdout(), LeaveAlternateScreen);
                Err(error)
            }
        }
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}
