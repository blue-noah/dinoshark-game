//! La rifinitura dei disegni ridotti dagli SVG secondo `docs/guida-pixel-art.md`: un contorno
//! esterno scuro, perché si leggano su uno sfondo che cambia (sezione 7), e l'ombra in basso, con
//! la luce dall'alto (sezione 6).
//!
//! I colori sono indici in [`crate::ground::PALETTE`], da 0.

/// Il contorno: il prugna scuro della tavolozza.
pub const OUTLINE: usize = 0;

/// Il tono più scuro di ogni colore della tavolozza, nella sua rampa: l'ombra.
pub const SHADE: [usize; 15] = [
    0,  // contorno: resta
    0,  // terra in ombra → contorno
    1,  // terra → terra in ombra
    2,  // terra chiara → terra
    3,  // luce dei sassi → terra chiara
    0,  // erba in ombra → contorno
    5,  // erba → erba in ombra
    6,  // erba alla luce → erba
    9,  // rosa → rosso
    1,  // rosso → terra in ombra, un rosso bruno
    2,  // arancione → terra
    10, // giallo → arancione
    13, // blu → viola
    0,  // viola → contorno
    4,  // crema → la luce dei sassi
];

/// Le righe in ombra in fondo a ogni colonna.
const SHADE_ROWS: usize = 2;

/// Il disegno `points`, `width` × `height`, con un punto di margine tutt'intorno occupato dal
/// contorno, e le ultime [`SHADE_ROWS`] righe di ogni colonna in ombra. Le parti sottili, come i
/// gambi, restano del loro colore: il contorno sta fuori. Restituisce il disegno nuovo, largo
/// `width + 2` e alto `height + 2`.
#[must_use]
pub fn finish(points: &[Option<usize>], width: usize, height: usize) -> Vec<Option<usize>> {
    let (w, h) = (width + 2, height + 2);
    let mut out = vec![None; w * h];
    for y in 0..height {
        for x in 0..width {
            out[(y + 1) * w + x + 1] = points[y * width + x];
        }
    }
    // L'ombra: dal basso di ogni colonna, fin dove c'è il disegno.
    let filled = out.clone();
    for x in 0..w {
        for y in 0..h {
            let Some(colour) = filled[y * w + x] else {
                continue;
            };
            let below_empty =
                (1..=SHADE_ROWS).any(|step| y + step >= h || filled[(y + step) * w + x].is_none());
            if below_empty && colour != OUTLINE {
                out[y * w + x] = Some(SHADE[colour]);
            }
        }
    }
    // Il contorno: i punti vuoti accanto al disegno, in orizzontale e in verticale, così si
    // toccano solo in diagonale e senza punti doppi negli angoli.
    for y in 0..h {
        for x in 0..w {
            if filled[y * w + x].is_some() {
                continue;
            }
            let near = |dx: isize, dy: isize| {
                let (nx, ny) = (x.checked_add_signed(dx), y.checked_add_signed(dy));
                matches!((nx, ny), (Some(nx), Some(ny)) if nx < w && ny < h && filled[ny * w + nx].is_some())
            };
            if near(-1, 0) || near(1, 0) || near(0, -1) || near(0, 1) {
                out[y * w + x] = Some(OUTLINE);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
