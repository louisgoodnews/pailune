//! Tests that both palettes keep WCAG AA contrast for text and button labels.

use super::contrast::{contrast, text_on};
use super::palette::{accent, danger, kind_style, muted, success, warning};
use super::visuals::{dark_visuals, light_visuals};
use super::*;
use crate::mod_engine::model::ModKind;

#[test]
fn text_colours_meet_wcag_aa_in_both_palettes() {
    [(false, dark_visuals()), (true, light_visuals())]
        .into_iter()
        .for_each(|(light, visuals)| {
            LIGHT.store(light, Ordering::Relaxed);
            let kinds = [ModKind::Json, ModKind::Raw, ModKind::Asi, ModKind::Mixed];
            let colours = [accent(), danger(), success(), warning(), muted()]
                .into_iter()
                .chain(kinds.map(|k| kind_style(k).1));
            colours.for_each(|c| {
                let ratio = contrast(c, visuals.panel_fill);
                assert!(
                    ratio >= 4.5,
                    "{c:?} on {:?}: {ratio:.2}",
                    visuals.panel_fill
                );
            });
            [accent(), danger(), success()]
                .into_iter()
                .for_each(|fill| {
                    let ratio = contrast(text_on(fill), fill);
                    assert!(ratio >= 4.5, "button label on {fill:?}: {ratio:.2}");
                });
        });
    LIGHT.store(false, Ordering::Relaxed);
}
