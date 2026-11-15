use lipgloss::prelude::*;

// Text styles for the screens (lipgloss).
// Credits: en.wikipedia.org/wiki/ANSI_escape_code, ansi.gabebanks.net (escape code generator).

pub fn title(width: u16, height: u16) -> Style {
    return Style::new()
        .bold()
        .foreground("#ff00ff")
        .padding((2, 4))
        .align(Position::Center)
        .width(width)
        .height(height)
    }

pub fn link(width: u16, height: u16) -> Style {
    return Style::new()
        .bold()
        .underline()
        .foreground("#ff85c8")
        .align(Position::Center)
        .width(width)
        .height(height)
}

#[allow(unused)]
pub fn left_directions(width: u16, height: u16) -> Style {
    return Style::new()
    .bold()
    .background("#383838")
    .align(Position::Left)
    .width(width)
    .height(height)
}

pub fn left_directions_transparent(width: u16, height: u16) -> Style {
    return Style::new()
    .bold()
    .align(Position::Left)
    .width(width)
    .height(height)
}

pub fn center_directions(width: u16, height: u16) -> Style {
    return Style::new()
    .bold()
    .background("#383838")
    .align(Position::Center)
    .width(width)
    .height(height)
}

pub fn center_directions_transparent(width: u16, height: u16) -> Style {
    return Style::new()
    .bold()
    .align(Position::Center)
    .width(width)
    .height(height)
}
#[allow(unused)]
pub fn descriptions() -> Style {
    return Style::new()
}

#[allow(unused)]
pub fn centered_menu(width: u16, height: u16) -> Style {
    return Style::new()
    .bold()
    .align(Position::Center)
    .width(width)
    .height(height)
}