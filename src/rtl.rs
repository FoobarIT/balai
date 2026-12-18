//! Écriture de droite à gauche, pour l'arabe.
//!
//! egui dessine bien chaque mot arabe, mais range les mots de gauche à droite. Une fois
//! l'image prête, ce module remet les mots de chaque ligne dans l'ordre de lecture.
//! La disposition des pages, elle, ne change pas.

use eframe::egui::epaint::text::{Galley, Glyph, PlacedRow, Row};
use eframe::egui::layers::ShapeIdx;
use eframe::egui::{Context, LayerId, Shape};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Right,
    Left,
    /// Espace ou ponctuation : suit ce qui l'entoure.
    Neutral,
}

/// À appeler quand toute la fenêtre est dessinée.
pub fn reorder(ctx: &Context) {
    let mut layers: Vec<LayerId> = ctx.memory(|memory| memory.layer_ids().collect());
    if !layers.contains(&LayerId::background()) {
        layers.push(LayerId::background());
    }
    ctx.graphics_mut(|graphics| {
        for layer in layers {
            let Some(list) = graphics.get_mut(layer) else {
                continue;
            };
            for index in 0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(index), |clipped| reorder_shape(&mut clipped.shape));
            }
        }
    });
}

fn reorder_shape(shape: &mut Shape) {
    match shape {
        Shape::Vec(shapes) => shapes.iter_mut().for_each(reorder_shape),
        Shape::Text(text) if is_arabic_galley(&text.galley) => {
            let galley = Arc::make_mut(&mut text.galley);
            let right = galley.rect.right();
            let several = galley.rows.len() > 1;
            for row in &mut galley.rows {
                if has_arabic(row) {
                    reorder_row(Arc::make_mut(&mut row.row));
                }
                // Un paragraphe s'aligne à droite, là où commence la lecture.
                if several {
                    row.pos.x += (right - row.pos.x - row.size.x).max(0.0);
                }
            }
        }
        _ => {}
    }
}

fn is_arabic_galley(galley: &Galley) -> bool {
    galley.rows.iter().any(has_arabic)
}

fn has_arabic(row: &PlacedRow) -> bool {
    row.glyphs
        .iter()
        .any(|glyph| side(glyph.chr) == Side::Right)
}

fn side(c: char) -> Side {
    match c {
        '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' => Side::Right,
        // Entre deux dossiers d'un chemin, qui se lit alors lui aussi de droite à gauche.
        '‹' => Side::Right,
        '%' | '°' => Side::Left,
        c if c.is_alphanumeric() => Side::Left,
        _ => Side::Neutral,
    }
}

/// Morceaux d'une ligne, dans leur nouvel ordre : un mot arabe, une ponctuation, ou toute
/// une suite de texte latin et de chiffres, qui garde son sens de lecture.
fn visual_order(sides: &[Side]) -> Vec<std::ops::Range<usize>> {
    let mut parts = Vec::new();
    let mut start = 0;
    while start < sides.len() {
        let end = match sides[start] {
            Side::Neutral => start + 1,
            Side::Right => {
                let rest = sides[start..].iter();
                start + rest.take_while(|&&s| s == Side::Right).count()
            }
            Side::Left => {
                let rest = sides[start..].iter();
                let reach = start + rest.take_while(|&&s| s != Side::Right).count();
                // La ponctuation finale appartient à la phrase arabe.
                let last = sides[start..reach].iter().rposition(|&s| s == Side::Left);
                start + last.unwrap_or(0) + 1
            }
        };
        parts.push(start..end);
        start = end;
    }
    parts.reverse();
    parts
}

fn reorder_row(row: &mut Row) {
    let sides: Vec<Side> = row.glyphs.iter().map(|glyph| side(glyph.chr)).collect();
    let Some(first) = row.glyphs.first().map(|glyph| glyph.pos.x) else {
        return;
    };
    let end = |glyph: &Glyph| glyph.pos.x + glyph.advance_width;
    let last = row.glyphs.last().map_or(first, end);
    // Relevées avant tout changement : chaque morceau s'arrête où le suivant commençait.
    let starts: Vec<f32> = row.glyphs.iter().map(|glyph| glyph.pos.x).collect();
    let mut x = first;
    let vertices = row.visuals.glyph_vertex_range.clone();
    let mut moved = eframe::egui::Rect::NOTHING;
    for part in visual_order(&sides) {
        let from = starts[part.start];
        let to = starts.get(part.end).copied().unwrap_or(last);
        for glyph in &mut row.glyphs[part] {
            glyph.pos.x += x - from;
            if glyph.uv_rect.is_nothing() {
                continue;
            }
            let start = glyph.first_vertex as usize;
            for vertex in start..(start + 4).min(vertices.end) {
                let pos = &mut row.visuals.mesh.vertices[vertex].pos;
                pos.x += x - from;
                moved.extend_with(*pos);
            }
        }
        x += to - from;
    }
    row.visuals.mesh_bounds = row.visuals.mesh_bounds.union(moved);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les lettres `A` à `Z` représentent l'arabe ; le reste garde son sens habituel.
    fn read(line: &str) -> String {
        let chars: Vec<char> = line.chars().collect();
        let sides: Vec<Side> = chars
            .iter()
            .map(|&c| {
                if c.is_ascii_uppercase() {
                    Side::Right
                } else {
                    side(c)
                }
            })
            .collect();
        let parts = visual_order(&sides).into_iter();
        parts.flat_map(|part| chars[part].to_vec()).collect()
    }

    #[test]
    fn words_are_read_from_right_to_left() {
        assert_eq!(read("UN DEUX TROIS"), "TROIS DEUX UN");
        assert_eq!(read("FIN."), ".FIN");
        assert_eq!(read("DISQUE c:\\jeux PLEIN"), "PLEIN c:\\jeux DISQUE");
        assert_eq!(read("IL RESTE 3.5 gb ICI"), "ICI 3.5 gb RESTE IL");
        assert_eq!(read("82% PLEIN"), "PLEIN 82%");
        assert_eq!(read("DOSSIER ‹ jeux ‹ a b"), "a b ‹ jeux ‹ DOSSIER");
        assert_eq!(read(""), "");
    }
}
