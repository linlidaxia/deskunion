use gtk::{IconTheme, gdk::Display, prelude::*};

/// Whether the active icon theme can actually render `name` (as opposed to
/// falling back to GTK's "image-missing" placeholder).
fn icon_available(name: &str) -> bool {
    let Some(display) = Display::default() else {
        return true;
    };
    let theme = IconTheme::for_display(&display);
    let paintable = theme.lookup_icon(
        name,
        &[],
        16,
        1,
        gtk::TextDirection::Ltr,
        gtk::IconLookupFlags::empty(),
    );
    paintable
        .file()
        .and_then(|f| f.path())
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .is_some_and(|file| file != "image-missing.png")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Connections,
    Audio,
    Logs,
    Settings,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Connections, Page::Audio, Page::Logs, Page::Settings];

    /// Speaker icon that renders under any theme. `audio-speakers-symbolic`
    /// is an Adwaita icon absent from GTK's built-in set on macOS; fall back
    /// to a universally available volume icon there.
    pub fn audio_speaker_icon() -> &'static str {
        if icon_available("audio-speakers-symbolic") {
            "audio-speakers-symbolic"
        } else {
            "audio-volume-high-symbolic"
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Connections => crate::i18n::t("Connections"),
            Page::Audio => crate::i18n::t("Audio"),
            Page::Logs => crate::i18n::t("Logs"),
            Page::Settings => crate::i18n::t("Settings"),
        }
    }

    pub fn icon(self) -> &'static str {
        // The first name is the Adwaita canonical icon; the fallback is
        // guaranteed to ship inside GTK's built-in icon resource set, which
        // is the only icon source on platforms without a system Adwaita theme
        // (notably macOS). Prefer the canonical name when the active theme
        // actually resolves it, otherwise use the fallback so the sidebar
        // never shows a broken "image-missing" glyph.
        let (canonical, fallback) = match self {
            Page::Connections => ("video-joined-displays-symbolic", "view-grid-symbolic"),
            Page::Audio => ("audio-speakers-symbolic", "audio-volume-high-symbolic"),
            Page::Logs => ("view-list-symbolic", "view-list-symbolic"),
            Page::Settings => ("emblem-system-symbolic", "emblem-system-symbolic"),
        };
        if icon_available(canonical) {
            canonical
        } else {
            fallback
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Page::Connections => "connections",
            Page::Audio => "audio",
            Page::Logs => "logs",
            Page::Settings => "settings",
        }
    }

    pub fn index(self) -> i32 {
        Page::ALL.iter().position(|page| *page == self).unwrap_or(0) as i32
    }

    pub fn from_index(index: i32) -> Self {
        usize::try_from(index)
            .ok()
            .and_then(|index| Page::ALL.get(index).copied())
            .unwrap_or(Page::Connections)
    }
}

#[cfg(test)]
mod tests {
    use super::Page;

    #[test]
    fn pages_round_trip_through_their_sidebar_index() {
        for page in Page::ALL {
            assert_eq!(Page::from_index(page.index()), page);
        }
        assert_eq!(Page::from_index(-1), Page::Connections);
        assert_eq!(Page::from_index(9), Page::Connections);
    }
}
