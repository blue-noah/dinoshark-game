//! I dati compressi sul disco, e come si scompattano al loro posto (ADR 0098).
//!
//! Il formato è quello dei blocchi LZ4: coppie di byte nuovi e di una copia di quelli già scritti. Non serve
//! memoria in più: il blocco si legge in fondo allo spazio dove andranno i dati, e si scompatta dall'inizio. Chi
//! scrive non raggiunge mai chi legge, perché la parte finale che non guadagna niente resta com'è, già al suo
//! posto: quando i due si incontrano il lavoro è finito.

/// La copia più corta: meno costerebbe più dei byte che risparmia.
const SHORTEST: usize = 4;
/// Il valore di metà di un primo byte che dice che la lunghezza continua nei byte dopo.
const MORE: usize = 15;

/// Un blocco che si sta scompattando: dove si legge e dove si scrive, nello stesso spazio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unpack {
    from: usize,
    to: usize,
}

/// I dati non hanno senso: il file è rovinato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken;

impl Unpack {
    /// Un blocco lungo `packed` byte in fondo a uno spazio di `bytes`.
    #[must_use]
    pub const fn new(bytes: usize, packed: usize) -> Self {
        Self {
            from: bytes.saturating_sub(packed),
            to: 0,
        }
    }

    /// Se i dati sono tutti al loro posto.
    #[must_use]
    pub const fn done(&self) -> bool {
        self.from == self.to
    }

    /// Scompatta ancora almeno `some` byte di `space`, o quelli che restano.
    ///
    /// # Errors
    ///
    /// Se il blocco è rovinato: in `space` può esserci di tutto.
    pub fn step(&mut self, space: &mut [u8], some: usize) -> Result<(), Broken> {
        let enough = self.to + some;
        while !self.done() && self.to < enough {
            let token = usize::from(self.byte(space)?);
            let new = self.length(space, token >> 4)?;
            self.copy(space, self.from, new)?;
            self.from += new;
            let back = usize::from(self.byte(space)?) | usize::from(self.byte(space)?) << 8;
            let mut left = SHORTEST + self.length(space, token & MORE)?;
            let source = self
                .to
                .checked_sub(back)
                .filter(|_| back > 0)
                .ok_or(Broken)?;
            // Una copia più lunga della sua distanza ripete sé stessa: un giro alla volta, e ogni giro raddoppia.
            while left > 0 {
                let part = left.min(self.to - source);
                self.copy(space, source, part)?;
                left -= part;
            }
            if self.to > self.from {
                return Err(Broken);
            }
        }
        Ok(())
    }

    fn byte(&mut self, space: &[u8]) -> Result<u8, Broken> {
        let byte = space.get(self.from).copied().ok_or(Broken)?;
        self.from += 1;
        Ok(byte)
    }

    /// Una lunghezza che comincia con `start`.
    fn length(&mut self, space: &[u8], start: usize) -> Result<usize, Broken> {
        let mut length = start;
        let mut more = start == MORE;
        while more {
            let byte = self.byte(space)?;
            length += usize::from(byte);
            more = byte == u8::MAX;
        }
        Ok(length)
    }

    /// Copia `count` byte da `source` dove si scrive.
    fn copy(&mut self, space: &mut [u8], source: usize, count: usize) -> Result<(), Broken> {
        if source + count > space.len() || self.to + count > space.len() {
            return Err(Broken);
        }
        space.copy_within(source..source + count, self.to);
        self.to += count;
        Ok(())
    }
}

/// Comprime `data`, sul computer con cui si compila, così che [`Unpack`] lo possa scompattare al suo posto.
#[cfg(not(target_arch = "m68k"))]
#[must_use]
pub fn pack(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    // Il punto in cui si è risparmiato di più: dopo, i dati restano come sono.
    let (mut best, mut cut, mut kept) = (0, 0, 0);
    let mut fresh = 0;
    for (at, back, length) in matches(data) {
        let literals = &data[fresh..at];
        let (new, old) = (literals.len(), length - SHORTEST);
        out.push(u8::try_from(new.min(MORE) << 4 | old.min(MORE)).unwrap_or(0));
        extend(&mut out, new);
        out.extend(literals);
        out.extend(u16::try_from(back).unwrap_or(0).to_le_bytes());
        extend(&mut out, old);
        fresh = at + length;
        if fresh > out.len() + best {
            (best, cut, kept) = (fresh - out.len(), fresh, out.len());
        }
    }
    out.truncate(kept);
    out.extend(&data[cut..]);
    out
}

/// I byte che continuano la lunghezza `length`.
#[cfg(not(target_arch = "m68k"))]
fn extend(out: &mut Vec<u8>, length: usize) {
    if let Some(mut left) = length.checked_sub(MORE) {
        while left >= 255 {
            out.push(255);
            left -= 255;
        }
        out.push(u8::try_from(left).unwrap_or(0));
    }
}

/// Le copie da fare, in ordine: dove, da quanti byte prima e quanto lunghe. Si sceglie dal fondo la strada che
/// costa meno.
#[cfg(not(target_arch = "m68k"))]
fn matches(data: &[u8]) -> Vec<(usize, usize, usize)> {
    use std::collections::HashMap;

    /// Quante copie possibili si guardano in ogni punto, quanto lunghe al più, e fin dove si prova anche ad
    /// accorciarle.
    const TRIES: usize = 128;
    const LONGEST: usize = 1024;
    const TRIMMED: usize = 64;
    let mut seen: HashMap<[u8; SHORTEST], Vec<usize>> = HashMap::new();
    let longest: Vec<(usize, usize)> = (0..data.len())
        .map(|at| {
            let Some(key) = data[at..].first_chunk::<SHORTEST>() else {
                return (0, 0);
            };
            let places = seen.entry(*key).or_default();
            let near = places.iter().rev().take(TRIES);
            let near = near.take_while(|from| u16::try_from(at - **from).is_ok());
            let mut found = (0, 0);
            for from in near {
                let same = data[*from..].iter().zip(&data[at..]).take(LONGEST);
                let length = same.take_while(|(one, other)| one == other).count();
                if length > found.0 {
                    found = (length, at - from);
                }
                if length == LONGEST {
                    break;
                }
            }
            places.push(at);
            found
        })
        .collect();
    // Il costo in byte da ogni punto alla fine, e la copia che conviene lì: 0 se conviene un byte nuovo.
    let mut costs = vec![0; data.len() + 1];
    let mut choices = vec![0; data.len()];
    for at in (0..data.len()).rev() {
        costs[at] = costs[at + 1] + 1;
        let longest = longest[at].0;
        for length in (SHORTEST..=longest.min(TRIMMED)).chain([longest]) {
            if length < SHORTEST {
                continue;
            }
            let more = (length - SHORTEST)
                .checked_sub(MORE)
                .map_or(0, |left| left / 255 + 1);
            let cost = costs[at + length] + 3 + more;
            if cost < costs[at] {
                (costs[at], choices[at]) = (cost, length);
            }
        }
    }
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        if choices[at] > 0 {
            out.push((at, longest[at].1, choices[at]));
        }
        at += choices[at].max(1);
    }
    out
}

#[cfg(test)]
mod tests;
