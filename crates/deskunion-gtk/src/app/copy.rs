//! User-facing text shared by the window's pages: toasts, placeholders
//! and the server certificate warning.
//! GNOME writes these in sentence case, and toasts stay short.

use std::fmt::Display;

pub(crate) fn no_authorized_devices() -> &'static str {
    crate::i18n::t("No authorized devices")
}

pub(crate) fn no_incoming_devices() -> &'static str {
    crate::i18n::t("No devices connected")
}

pub(crate) fn no_audio_streams() -> &'static str {
    crate::i18n::t("No active streams")
}

pub(crate) fn device_paired(pos: impl Display) -> String {
    crate::i18n::tf("Device paired on the {pos}", &[("{pos}", &pos.to_string())])
}

pub(crate) fn device_waiting(addr: impl Display) -> String {
    crate::i18n::tf(
        "{addr} is waiting: every screen edge is taken",
        &[("{addr}", &addr.to_string())],
    )
}

pub(crate) fn connected_to_server(addr: impl Display) -> String {
    crate::i18n::tf("Connected to server {addr}", &[("{addr}", &addr.to_string())])
}

pub(crate) fn server_identity_changed_title() -> &'static str {
    crate::i18n::t("Server certificate changed")
}

pub(crate) fn server_identity_blocked() -> &'static str {
    crate::i18n::t("DeskUnion does not connect until you trust the new certificate")
}

/// Pango markup: a wrapped fingerprint must not gain hyphens, or it no
/// longer matches what the server shows.
pub(crate) fn server_identity_changed(expected: &str, got: &str) -> String {
    let fingerprint = |text: &str| {
        format!(
            "<span font_family=\"monospace\" insert_hyphens=\"false\">{}</span>",
            gtk::glib::markup_escape_text(text)
        )
    };
    let (expected, got) = (fingerprint(expected), fingerprint(got));
    crate::i18n::tf(
        "The server shows a different certificate than the one it showed before. \
         Trust it only if you reinstalled DeskUnion on the server or replaced its \
         certificate; otherwise another computer may be answering in its place.\n\n\
         Previous SHA-256 fingerprint:\n{expected}\n\nNew SHA-256 fingerprint:\n{got}",
        &[("{expected}", &expected), ("{got}", &got)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Words that keep their capital in the middle of a sentence.
    const PROPER: [&str; 2] = ["SHA-256", "DeskUnion"];

    fn assert_sentence_case(text: &str) {
        let mut words = text.split_whitespace();
        let first = words.next().expect("empty text");
        let starts_upper = first.chars().next().is_some_and(|c| !c.is_lowercase());
        assert!(starts_upper, "{text:?} must start with a capital");
        for word in words {
            let capital = word.chars().next().is_some_and(char::is_uppercase);
            assert!(
                !capital || PROPER.contains(&word),
                "{text:?} is not in sentence case: {word:?}"
            );
        }
    }

    #[test]
    fn placeholders_and_toasts_use_sentence_case() {
        for title in [
            no_authorized_devices(),
            no_incoming_devices(),
            no_audio_streams(),
        ] {
            assert_sentence_case(title);
        }
        assert_sentence_case(&device_paired("right"));
        assert_sentence_case(&connected_to_server("192.0.2.1:4242"));
        assert_sentence_case(&device_waiting("192.0.2.1:4242"));
        assert_sentence_case(server_identity_changed_title());
        assert_sentence_case(server_identity_blocked());
    }

    /// the user can only judge the change by comparing both fingerprints,
    /// e.g. with the one the server shows on its own screen
    #[test]
    fn the_identity_warning_shows_both_fingerprints() {
        let text = server_identity_changed("aa:bb", "cc:dd");
        assert!(text.contains("aa:bb") && text.contains("cc:dd"));
        assert!(text.find("aa:bb") < text.find("cc:dd"));
    }
}
