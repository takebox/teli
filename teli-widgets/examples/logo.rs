//! # [Teli] `TeliLogo` example
//!
//! The latest version of this example is available in the [widget examples] folder in the
//! repository.
//!
//! Please note that the examples are designed to be run against the `main` branch of the Github
//! repository. This means that you may not be able to compile with the latest release version on
//! crates.io, or the one that you have installed locally.
//!
//! See the [examples readme] for more information on finding examples that match the version of the
//! library you are using.
//!
//! [Teli]: https://github.com/teli/teli
//! [widget examples]: https://github.com/teli/teli/blob/main/teli-widgets/examples
//! [examples readme]: https://github.com/teli/teli/blob/main/examples/README.md

use std::env::args;

use color_eyre::Result;
use crossterm::event;
use teli::layout::{Constraint, Layout};
use teli::widgets::{TeliLogo, TeliLogoSize};
use teli::{DefaultTerminal, Frame, TerminalOptions, Viewport};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = teli::init_with_options(TerminalOptions {
        viewport: Viewport::Inline(3),
    });
    let size = match args().nth(1).as_deref() {
        Some("small") => TeliLogoSize::Small,
        Some("tiny") => TeliLogoSize::Tiny,
        _ => TeliLogoSize::default(),
    };
    let result = run(terminal, size);
    teli::restore();
    println!();
    result
}

/// Run the application.
fn run(mut terminal: DefaultTerminal, size: TeliLogoSize) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, size))?;
        if event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

/// Render the UI with a logo.
fn render(frame: &mut Frame, size: TeliLogoSize) {
    let layout = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]);
    let [top, bottom] = frame.area().layout(&layout);

    frame.render_widget("Powered by", top);
    frame.render_widget(TeliLogo::new(size), bottom);
}
