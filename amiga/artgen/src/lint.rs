//! Controlli automatici sui disegni a caratteri, dalla lista di controllo di
//! `docs/guida-pixel-art.md`: `.` è il trasparente, ogni altro carattere un colore.

/// I punti che non hanno, tra gli otto vicini, nessun punto dello stesso colore: i punti soli
/// (guida, sezione 9). Le diagonali contano, perché una linea a 45° è fatta di punti che si
/// toccano per lo spigolo.
#[must_use]
pub fn lone(rows: &[&str]) -> Vec<(usize, usize)> {
    let at = |x: usize, y: usize| rows.get(y).and_then(|row| row.as_bytes().get(x)).copied();
    let mut found = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, symbol) in row.bytes().enumerate() {
            if symbol == b'.' {
                continue;
            }
            let alone = (y.saturating_sub(1)..=y + 1)
                .flat_map(|near_y| {
                    (x.saturating_sub(1)..=x + 1).map(move |near_x| (near_x, near_y))
                })
                .filter(|&near| near != (x, y))
                .all(|(near_x, near_y)| at(near_x, near_y) != Some(symbol));
            if alone {
                found.push((x, y));
            }
        }
    }
    found
}

/// I punti di un colore diverso da `outline` che toccano il fuori, cioè il trasparente o il bordo
/// del disegno, su uno dei quattro lati: dove manca il contorno (guida, sezione 7).
#[must_use]
pub fn bare(rows: &[&str], outline: u8) -> Vec<(usize, usize)> {
    let outside = |x: Option<usize>, y: Option<usize>| {
        let symbol = x
            .zip(y)
            .and_then(|(x, y)| rows.get(y).and_then(|row| row.as_bytes().get(x)).copied());
        symbol.is_none_or(|symbol| symbol == b'.')
    };
    let mut found = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, symbol) in row.bytes().enumerate() {
            if symbol == b'.' || symbol == outline {
                continue;
            }
            let sides = [
                (x.checked_sub(1), Some(y)),
                (Some(x + 1), Some(y)),
                (Some(x), y.checked_sub(1)),
                (Some(x), Some(y + 1)),
            ];
            if sides.into_iter().any(|(x, y)| outside(x, y)) {
                found.push((x, y));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests;
