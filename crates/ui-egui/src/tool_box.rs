//! The Tools palette's three widths (the design's "caixa de ferramentas"): one column of icons (44 px), two (76 px), or one
//! column of icon and name (148 px). The palette keeps what it draws in `lib.rs` (`BimApp::tool_column`); this holds only the
//! mode, so the choice is one place and the rest of the window reads it.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// One column of icons, no names.
    OneColumn,
    /// Two columns of icons, no names.
    TwoColumns,
    /// One column, each tool's icon and name, (the tabs are one button over the tools).
    Names,
}

thread_local! {
    /// The window starts in two columns of icons (the design's 76 px). The tests are written round the names, so they start with them.
    static MODE: std::cell::Cell<Mode> = const { std::cell::Cell::new(if cfg!(test) { Mode::Names } else { Mode::TwoColumns }) };
    /// Tests only: whether the docks have the design's widths. The window's thousands of tests pin their clicks to the canvas the
    /// older widths left, so they keep those; a test of the layout asks for the design's.
    /// Whether the column shows the fixed "Essential" list (Select, Model, Annotate, Modify) rather than a ribbon tab's panels. The
    /// tabs stay what they were, under "More tools".
    static ESSENTIAL: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// A tool drawn disabled without a disabled `Ui` (see `essential_tools`).
    static FORCED_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    #[cfg(test)]
    static DESIGN_WIDTHS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::OneColumn, Mode::TwoColumns, Mode::Names];

    /// The palette's width, with the card's margins in.
    pub fn width(self) -> f32 {
        match self {
            Mode::OneColumn => 44.0,
            Mode::TwoColumns => 76.0,
            Mode::Names => 148.0,
        }
    }

    /// What the settings file keeps.
    pub fn code(self) -> &'static str {
        match self {
            Mode::OneColumn => "one",
            Mode::TwoColumns => "two",
            Mode::Names => "names",
        }
    }

    pub fn from_code(code: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.code() == code)
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::OneColumn => "Icons, 1 column",
            Mode::TwoColumns => "Icons, 2 columns",
            Mode::Names => "Icons and names",
        }
    }

    /// The tools of a row are icons alone.
    pub fn icons_only(self) -> bool {
        self != Mode::Names
    }
}

/// The mode the palette is in.
pub fn mode() -> Mode {
    MODE.with(std::cell::Cell::get)
}

pub fn set_mode(m: Mode) {
    MODE.with(|c| c.set(m));
}

/// Whether the tools being drawn in the palette are icons alone.
pub fn icons_only() -> bool {
    mode().icons_only()
}

#[cfg(test)]
pub fn use_design_widths() {
    DESIGN_WIDTHS.with(|c| c.set(true));
}

/// Whether the docks have the design's widths (always, outside the tests).
pub fn design_widths() -> bool {
    !legacy()
}

fn legacy() -> bool {
    #[cfg(test)]
    {
        !DESIGN_WIDTHS.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        false
    }
}

/// How wide the side holding the Tools palette alone starts.
pub fn tools_width() -> f32 {
    if legacy() { 240.0 } else { mode().width() }
}

/// How wide the right side (Settings over the Navigator) starts: the design's 264 px.
pub fn right_width() -> f32 {
    if legacy() { 302.0 } else { 264.0 }
}

/// Whether the Tools palette lists the essential tools, in the design's layout.
pub fn essential() -> bool {
    design_widths() && ESSENTIAL.with(std::cell::Cell::get)
}

pub fn set_essential(on: bool) {
    ESSENTIAL.with(|e| e.set(on));
}

pub fn force_off(on: bool) {
    FORCED_OFF.with(|e| e.set(on));
}

pub fn forced_off() -> bool {
    FORCED_OFF.with(std::cell::Cell::get)
}
