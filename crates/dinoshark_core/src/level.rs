//! Il livello: una griglia di caselle in unità di casella, con l'asse y verso l'alto.

use alloc::{vec, vec::Vec};
use core::fmt;

use glam::IVec2;

use crate::fixed::{Fixed, FixedVec2};

use crate::critter::Species;
use crate::food::Food;

/// Il carattere di un cibo nei livelli disegnati a caratteri: il livello dice dove, il mondo
/// sceglie quale con [`Level::serve`].
pub const FOOD_SYMBOL: char = '*';

/// Una casella del livello.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Solid,
    /// Il letto: raggiungerlo chiude la giornata.
    Bed,
    /// Un ponte arcobaleno: ci si cammina sopra, ma da sotto e di lato si passa attraverso.
    Bridge,
}

/// Un livello pronto da giocare.
///
/// La casella `(x, y)` occupa il quadrato da `(x, y)` a `(x + 1, y + 1)`; la riga `y = 0` è in basso.
/// Ai lati il mondo è chiuso da muri; sotto il livello ci sono le buche.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    width: i32,
    height: i32,
    tiles: Vec<Tile>,
    /// Dove comincia ogni riga di `tiles`, dal basso: una somma al posto di una moltiplicazione.
    rows: Vec<usize>,
    /// Il numero della piattaforma di ogni casella solida, uguale per quelle che si toccano di lato o
    /// sopra; 0 per le altre.
    platforms: Vec<u8>,
    start: FixedVec2,
    foods: Vec<(IVec2, Food)>,
    critters: Vec<(IVec2, Species)>,
    bed: Option<FixedVec2>,
}

/// Una buca: le colonne vicine senza terra sul fondo del livello.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pit {
    /// La prima colonna.
    pub left: i32,
    /// La colonna dopo l'ultima, dove ricomincia la terra o finisce il livello.
    pub right: i32,
    /// La riga in cima, alla pari con la più bassa delle due sponde.
    pub top: i32,
}

/// Perché un testo non descrive un livello valido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelError {
    Empty,
    MissingStart,
    MultipleStarts,
    /// Riga e colonna contano da 1, dall'alto a sinistra, come in un editor.
    UnknownSymbol {
        row: usize,
        column: usize,
        symbol: char,
    },
}

impl fmt::Display for LevelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(formatter, "il livello è vuoto"),
            Self::MissingStart => write!(formatter, "il livello non ha una partenza 'S'"),
            Self::MultipleStarts => write!(formatter, "il livello ha più di una partenza 'S'"),
            Self::UnknownSymbol {
                row,
                column,
                symbol,
            } => write!(
                formatter,
                "simbolo sconosciuto '{symbol}' alla riga {row}, colonna {column}"
            ),
        }
    }
}

impl core::error::Error for LevelError {}

impl Level {
    /// Legge un livello disegnato a caratteri, dall'alto in basso.
    ///
    /// `#` solido, `=` ponte arcobaleno, `.` o spazio vuoto, `S` partenza, `B` letto, una lettera
    /// minuscola un cibo (vedi [`Food::symbol`]), `G` o `L` un animaletto demoniaco (vedi
    /// [`Species::symbol`]). Le righe vuote in testa e in coda
    /// sono ignorate; le righe più corte sono completate con caselle vuote.
    ///
    /// # Errors
    ///
    /// [`LevelError`] se il testo è vuoto, se la partenza manca o è ripetuta, o se contiene un
    /// simbolo sconosciuto.
    pub fn from_ascii(text: &str) -> Result<Self, LevelError> {
        let rows: Vec<&str> = text.lines().collect();
        let first = rows.iter().position(|row| !row.trim().is_empty());
        let last = rows.iter().rposition(|row| !row.trim().is_empty());
        let (Some(first), Some(last)) = (first, last) else {
            return Err(LevelError::Empty);
        };
        let rows = &rows[first..=last];

        let height = rows.len();
        let width = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0);
        let mut tiles = vec![Tile::Empty; width * height];
        let mut start = None;
        let mut foods = Vec::new();
        let mut critters = Vec::new();

        for (row_index, row) in rows.iter().enumerate() {
            let y = height - 1 - row_index;
            for (x, symbol) in row.chars().enumerate() {
                let tile = match symbol {
                    '#' => Tile::Solid,
                    '=' => Tile::Bridge,
                    '.' | ' ' => Tile::Empty,
                    'B' => Tile::Bed,
                    'S' => {
                        if start.replace((x, y)).is_some() {
                            return Err(LevelError::MultipleStarts);
                        }
                        Tile::Empty
                    }
                    FOOD_SYMBOL => {
                        let food = Food::ALL[foods.len() % Food::ALL.len()];
                        foods.push((IVec2::new(to_i32(x), to_i32(y)), food));
                        Tile::Empty
                    }
                    _ if let Some(species) = Species::from_symbol(symbol) => {
                        critters.push((IVec2::new(to_i32(x), to_i32(y)), species));
                        Tile::Empty
                    }
                    _ => {
                        return Err(LevelError::UnknownSymbol {
                            row: row_index + 1,
                            column: x + 1,
                            symbol,
                        });
                    }
                };
                tiles[y * width + x] = tile;
            }
        }

        let (start_x, start_y) = start.ok_or(LevelError::MissingStart)?;
        let mut level = Self {
            width: to_i32(width),
            height: to_i32(height),
            platforms: number_platforms(&tiles, width),
            tiles,
            rows: (0..height).map(|y| y * width).collect(),
            start: FixedVec2::from_tile(IVec2::new(to_i32(start_x), to_i32(start_y)))
                + FixedVec2::new(Fixed::HALF, Fixed::ZERO),
            foods,
            critters,
            bed: None,
        };
        level.bed = level.find_bed();
        Ok(level)
    }

    #[must_use]
    pub fn width(&self) -> i32 {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> i32 {
        self.height
    }

    /// Il punto di partenza: il centro della base della casella `S`.
    #[must_use]
    pub fn start(&self) -> FixedVec2 {
        self.start
    }

    /// Il centro della base del primo letto disegnato, leggendo dall'alto a sinistra.
    #[must_use]
    pub fn bed(&self) -> Option<FixedVec2> {
        self.bed
    }

    fn find_bed(&self) -> Option<FixedVec2> {
        let mut tiles = (0..self.height)
            .rev()
            .flat_map(|y| (0..self.width).map(move |x| (x, y)));
        tiles
            .find(|(x, y)| self.tile(*x, *y) == Tile::Bed)
            .map(|(x, y)| {
                FixedVec2::from_tile(IVec2::new(x, y)) + FixedVec2::new(Fixed::HALF, Fixed::ZERO)
            })
    }

    /// I cibi da mangiare e la casella in cui si trovano, nell'ordine in cui sono disegnati. Appena
    /// letto, un livello offre tutti i cibi a turno.
    #[must_use]
    pub fn foods(&self) -> &[(IVec2, Food)] {
        &self.foods
    }

    /// Lo stesso livello con i cibi del `menu`, a turno nell'ordine in cui sono disegnati. Con un
    /// menu vuoto i cibi restano quelli che erano.
    #[must_use]
    pub fn serve(mut self, menu: &[Food]) -> Self {
        for (food, served) in self.foods.iter_mut().zip(menu.iter().cycle()) {
            food.1 = *served;
        }
        self
    }

    /// Gli animaletti demoniaci e la casella in cui si trovano, nell'ordine in cui sono disegnati.
    #[must_use]
    pub fn critters(&self) -> &[(IVec2, Species)] {
        &self.critters
    }

    /// Lo stesso livello senza gli animaletti di posto `away` in [`Level::critters`]: dove lo schermo non ne può
    /// mostrare tanti insieme.
    #[must_use]
    pub fn without_critters(mut self, away: &[usize]) -> Self {
        let mut index = 0;
        self.critters.retain(|_| {
            index += 1;
            !away.contains(&(index - 1))
        });
        self
    }

    /// La piattaforma di cui fa parte la casella solida `tile`: tutte le caselle solide collegate a
    /// lei di lato, sopra o sotto. Vuota se `tile` non è solida o è fuori dal livello.
    #[must_use]
    pub fn platform_of(&self, tile: IVec2) -> Vec<IVec2> {
        // Si visitano solo le caselle della griglia, una volta ciascuna: fuori dai lati il mondo è
        // un muro, che non fa parte di nessuna piattaforma.
        let mut seen = vec![false; self.tiles.len()];
        let mut platform = Vec::new();
        let mut frontier = vec![tile];
        while let Some(at) = frontier.pop() {
            let Some(index) = self.index(at) else {
                continue;
            };
            // Ogni casella si guarda una volta sola, solida o no.
            if core::mem::replace(&mut seen[index], true) {
                continue;
            }
            if self.tiles[index] != Tile::Solid {
                continue;
            }
            platform.push(at);
            frontier.extend(
                [IVec2::X, IVec2::Y]
                    .into_iter()
                    .flat_map(|side| [at + side, at - side]),
            );
        }
        platform
    }

    /// Le due caselle sono solide e della stessa piattaforma: come cercare la seconda in
    /// [`Level::platform_of`] della prima, senza visitarla.
    #[must_use]
    pub(crate) fn same_platform(&self, a: IVec2, b: IVec2) -> bool {
        let number = |at| self.index(at).map_or(0, |index| self.platforms[index]);
        number(a) != 0 && number(a) == number(b)
    }

    /// Le buche del livello, da sinistra.
    #[must_use]
    pub fn pits(&self) -> Vec<Pit> {
        let mut pits: Vec<Pit> = Vec::new();
        for x in (0..self.width).filter(|x| !self.is_solid(*x, 0)) {
            match pits.last_mut() {
                Some(pit) if pit.right == x => pit.right += 1,
                _ => pits.push(Pit {
                    left: x,
                    right: x + 1,
                    top: 0,
                }),
            }
        }
        for pit in &mut pits {
            // Le sponde hanno almeno una casella di terra, se no sarebbero buca anche loro.
            pit.top = self.shore(pit.left - 1).min(self.shore(pit.right)) - 1;
        }
        pits
    }

    /// Quante caselle di terra ci sono una sull'altra nella colonna `x`, dal fondo.
    fn shore(&self, x: i32) -> i32 {
        let ground = (0..self.height).take_while(|y| self.is_solid(x, *y));
        ground.fold(0, |rows, _| rows + 1)
    }

    /// Lo stesso livello con ogni buca chiusa da un ponte arcobaleno, alla pari con le sponde: nel
    /// gioco più facile non si cade mai.
    #[must_use]
    pub fn bridge_pits(self) -> Self {
        self.cover_pits(Tile::Empty, Tile::Bridge)
    }

    /// Lo stesso livello senza i ponti che chiudono le buche, per il gioco più difficile. I ponti
    /// più in alto delle sponde restano: sono piattaforme.
    #[must_use]
    pub fn open_pits(self) -> Self {
        self.cover_pits(Tile::Bridge, Tile::Empty)
    }

    /// In cima a ogni buca, le caselle `old` diventano `new`.
    fn cover_pits(mut self, old: Tile, new: Tile) -> Self {
        for pit in self.pits() {
            for x in pit.left..pit.right {
                if let Some(index) = self.index(IVec2::new(x, pit.top))
                    && self.tiles[index] == old
                {
                    self.tiles[index] = new;
                }
            }
        }
        self
    }

    /// La posizione nella griglia della casella `at`, se sta nel livello.
    fn index(&self, at: IVec2) -> Option<usize> {
        let inside = (0..self.width).contains(&at.x) && (0..self.height).contains(&at.y);
        inside.then(|| usize::try_from(at.y * self.width + at.x).unwrap_or_default())
    }

    /// La casella in `(x, y)`. Fuori dai lati c'è un muro; sopra e sotto il livello, il vuoto.
    #[must_use]
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || x >= self.width {
            return Tile::Solid;
        }
        // Senza indici che possono andare in panico: solo così il compilatore dello Z80 sa che chi passa di
        // qui non rientra, e tiene le sue variabili in memoria fissa (ADR 0076).
        let row = usize::try_from(y).ok().and_then(|y| self.rows.get(y));
        row.zip(usize::try_from(x).ok())
            .and_then(|(start, x)| self.tiles.get(start + x))
            .copied()
            .unwrap_or(Tile::Empty)
    }

    #[must_use]
    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        self.tile(x, y) == Tile::Solid
    }
}

/// Il numero della piattaforma di ogni casella di `tiles`, righe di `width` caselle ([`Level::same_platform`]).
fn number_platforms(tiles: &[Tile], width: usize) -> Vec<u8> {
    let mut numbers = vec![0; tiles.len()];
    let mut last = 0;
    for at in 0..tiles.len() {
        if tiles[at] != Tile::Solid {
            continue;
        }
        let left = if at % width == 0 { 0 } else { numbers[at - 1] };
        let below = at.checked_sub(width).map_or(0, |below| numbers[below]);
        numbers[at] = match (left, below) {
            (0, 0) => {
                last += 1;
                last
            }
            (0, number) | (number, 0) => number,
            (left, below) => {
                // Due piattaforme si uniscono qui: prendono lo stesso numero.
                for number in &mut numbers[..at] {
                    if *number == below {
                        *number = left;
                    }
                }
                left
            }
        };
    }
    numbers
}

/// I livelli sono piccoli: le dimensioni stanno sempre in un `i32`.
fn to_i32(value: usize) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "\
....B
.S...
##.##
";

    #[test]
    fn given_a_drawn_level_when_parsing_then_size_start_and_tiles_match_the_drawing() {
        let level = Level::from_ascii(SMALL).unwrap();

        assert_eq!(level.width(), 5);
        assert_eq!(level.height(), 3);
        assert_eq!(
            level.start(),
            FixedVec2::new(Fixed::ratio(3, 2), Fixed::ONE)
        );
        assert_eq!(level.tile(0, 0), Tile::Solid);
        assert_eq!(level.tile(2, 0), Tile::Empty);
        assert_eq!(level.tile(1, 1), Tile::Empty);
        assert_eq!(level.tile(4, 2), Tile::Bed);
    }

    #[test]
    fn given_a_bridge_drawn_in_a_level_when_parsing_then_its_tiles_are_bridges_and_not_solid() {
        let level = Level::from_ascii("S...\n#==#").unwrap();

        assert_eq!(level.tile(1, 0), Tile::Bridge);
        assert_eq!(level.tile(2, 0), Tile::Bridge);
        assert!(!level.is_solid(1, 0));
    }

    #[test]
    fn given_foods_drawn_in_a_level_when_parsing_then_each_is_where_it_was_drawn_offering_every_food_in_turn()
     {
        let level = Level::from_ascii("..*\nS*.\n###").unwrap();

        assert_eq!(
            level.foods(),
            &[
                (IVec2::new(2, 2), Food::ALL[0]),
                (IVec2::new(1, 1), Food::ALL[1]),
            ]
        );
        assert_eq!(level.tile(1, 1), Tile::Empty);
        assert_eq!(level.tile(2, 2), Tile::Empty);
    }

    #[test]
    fn given_more_foods_than_there_are_kinds_when_parsing_then_they_start_again_from_the_first() {
        let row = "*".repeat(Food::ALL.len() + 1);
        let level = Level::from_ascii(&format!(
            ".{row}\nS{}\n{}",
            ".".repeat(row.len()),
            "#".repeat(row.len() + 1)
        ))
        .unwrap();

        assert_eq!(level.foods().last().unwrap().1, Food::ALL[0]);
    }

    #[test]
    fn given_some_critters_to_leave_out_when_changing_a_level_then_the_others_stay_where_they_were()
    {
        let level = Level::from_ascii("GLD\nS..\n###").unwrap();
        let all = level.critters().to_vec();

        let fewer = level.clone().without_critters(&[0, 2]);

        assert_eq!(fewer.critters(), [all[1]]);
        assert_eq!(level.without_critters(&[]).critters(), all);
    }

    #[test]
    fn given_a_menu_when_serving_a_level_then_its_foods_take_turns_where_they_were() {
        let level = Level::from_ascii("***\nS..\n###").unwrap();

        let served = level.clone().serve(&[Food::Banana, Food::Lemon]);

        let foods: Vec<Food> = served.foods().iter().map(|(_, food)| *food).collect();
        assert_eq!(foods, [Food::Banana, Food::Lemon, Food::Banana]);
        let tiles: Vec<IVec2> = served.foods().iter().map(|(tile, _)| *tile).collect();
        let drawn: Vec<IVec2> = level.foods().iter().map(|(tile, _)| *tile).collect();
        assert_eq!(tiles, drawn);
        assert_eq!(level.clone().serve(&[]), level);
    }

    #[test]
    fn given_a_level_without_food_when_parsing_then_there_is_nothing_to_eat() {
        let level = Level::from_ascii(SMALL).unwrap();

        assert_eq!(level.foods(), []);
    }

    #[test]
    fn given_a_level_with_beds_when_looking_for_the_bed_then_the_first_one_drawn_is_found() {
        let level = Level::from_ascii("B...\nS..B\n####").unwrap();

        assert_eq!(
            level.bed(),
            Some(FixedVec2::new(Fixed::HALF, Fixed::from_int(2)))
        );
    }

    #[test]
    fn given_a_level_without_a_bed_when_looking_for_it_then_there_is_none() {
        let level = Level::from_ascii("S..\n###").unwrap();

        assert_eq!(level.bed(), None);
    }

    #[test]
    fn given_a_position_outside_the_sides_when_reading_the_tile_then_it_is_a_wall() {
        let level = Level::from_ascii(SMALL).unwrap();

        assert_eq!(level.tile(-1, 1), Tile::Solid);
        assert_eq!(level.tile(5, 1), Tile::Solid);
        assert_eq!(level.tile(-1, -5), Tile::Solid);
        assert!(level.is_solid(5, 10));
    }

    #[test]
    fn given_a_position_above_or_below_the_level_when_reading_the_tile_then_it_is_empty() {
        let level = Level::from_ascii(SMALL).unwrap();

        assert_eq!(level.tile(2, -1), Tile::Empty);
        assert_eq!(level.tile(0, 3), Tile::Empty);
        assert!(!level.is_solid(0, -1));
    }

    #[test]
    fn given_blank_lines_around_the_drawing_when_parsing_then_they_are_ignored() {
        let level = Level::from_ascii("\n\n  \nS\n#\n\n").unwrap();

        assert_eq!(level.height(), 2);
        assert_eq!(level.start(), FixedVec2::new(Fixed::HALF, Fixed::ONE));
    }

    #[test]
    fn given_rows_of_different_length_when_parsing_then_short_rows_are_completed_with_empty_tiles()
    {
        let level = Level::from_ascii("S\n###").unwrap();

        assert_eq!(level.width(), 3);
        assert_eq!(level.tile(2, 1), Tile::Empty);
        assert_eq!(level.tile(2, 0), Tile::Solid);
    }

    #[test]
    fn given_spaces_when_parsing_then_they_are_empty_tiles() {
        let level = Level::from_ascii("S \n##").unwrap();

        assert_eq!(level.tile(1, 1), Tile::Empty);
    }

    #[test]
    fn given_only_blank_lines_when_parsing_then_the_level_is_empty() {
        assert_eq!(Level::from_ascii(" \n\n"), Err(LevelError::Empty));
    }

    #[test]
    fn given_no_start_when_parsing_then_the_start_is_missing() {
        assert_eq!(Level::from_ascii("...\n###"), Err(LevelError::MissingStart));
    }

    #[test]
    fn given_two_starts_when_parsing_then_the_start_is_repeated() {
        assert_eq!(
            Level::from_ascii("S.S\n###"),
            Err(LevelError::MultipleStarts)
        );
    }

    #[test]
    fn given_an_unknown_symbol_when_parsing_then_its_row_and_column_are_reported() {
        assert_eq!(
            Level::from_ascii("S..\n#x#"),
            Err(LevelError::UnknownSymbol {
                row: 2,
                column: 2,
                symbol: 'x'
            })
        );
    }

    #[test]
    fn given_each_error_when_displaying_it_then_the_message_explains_the_problem() {
        assert_eq!(LevelError::Empty.to_string(), "il livello è vuoto");
        assert_eq!(
            LevelError::MissingStart.to_string(),
            "il livello non ha una partenza 'S'"
        );
        assert_eq!(
            LevelError::MultipleStarts.to_string(),
            "il livello ha più di una partenza 'S'"
        );
        assert_eq!(
            LevelError::UnknownSymbol {
                row: 2,
                column: 3,
                symbol: 'x'
            }
            .to_string(),
            "simbolo sconosciuto 'x' alla riga 2, colonna 3"
        );
    }

    #[test]
    fn given_critters_drawn_in_a_level_when_parsing_then_they_are_listed_in_reading_order_on_empty_tiles()
     {
        let level = Level::from_ascii("..L.\nSG..\n####").unwrap();

        assert_eq!(
            level.critters(),
            &[
                (IVec2::new(2, 2), Species::Snail),
                (IVec2::new(1, 1), Species::Crab)
            ]
        );
        assert_eq!(level.tile(2, 2), Tile::Empty);
        assert_eq!(level.tile(1, 1), Tile::Empty);
    }

    #[test]
    fn given_a_level_with_pits_when_looking_for_them_then_each_has_its_columns_and_its_lower_shore()
    {
        let level = Level::from_ascii("....#.\n.S..#.\n##..#.\n##..#.").unwrap();

        let pit = |left, right, top| Pit { left, right, top };
        // La seconda arriva al muro in fondo al livello, alto quanto il livello.
        assert_eq!(level.pits(), [pit(2, 4, 1), pit(5, 6, 3)]);
        let flat = Level::from_ascii("S..\n###").unwrap();
        assert_eq!(flat.pits(), []);
        // Una piattaforma sospesa non chiude la buca; vale la sponda più bassa.
        let hanging = Level::from_ascii("..#..\n#....\n#.S..\n#...#").unwrap();
        assert_eq!(hanging.pits(), [pit(1, 4, 0)]);
    }

    #[test]
    fn given_a_level_with_pits_when_bridging_them_then_only_their_empty_top_becomes_a_bridge() {
        let level = Level::from_ascii(".S......\n##..#=.#\n##..#..#").unwrap();

        let bridged = level.clone().bridge_pits();

        let drawn = Level::from_ascii(".S......\n##==#==#\n##..#..#").unwrap();
        assert_eq!(bridged, drawn);
        assert_eq!(bridged.clone().bridge_pits(), bridged);
        let bed = Level::from_ascii("S....\n#.B.#").unwrap().bridge_pits();
        assert_eq!(bed.tile(1, 0), Tile::Bridge);
        assert_eq!(bed.tile(2, 0), Tile::Bed);
    }

    const PLATFORMS: &str = "\
.....#
.###.#
...#..
S.....
######
";

    #[test]
    fn given_a_solid_tile_when_finding_its_platform_then_every_solid_tile_touching_it_is_included()
    {
        let level = Level::from_ascii(PLATFORMS).unwrap();

        let mut platform = level.platform_of(IVec2::new(1, 3));
        platform.sort_by_key(|tile| (tile.y, tile.x));

        assert_eq!(
            platform,
            vec![
                IVec2::new(3, 2),
                IVec2::new(1, 3),
                IVec2::new(2, 3),
                IVec2::new(3, 3)
            ]
        );
        assert_eq!(level.platform_of(IVec2::new(5, 4)).len(), 2);
    }

    #[test]
    fn given_an_empty_or_outside_tile_when_finding_its_platform_then_there_is_none() {
        let level = Level::from_ascii(PLATFORMS).unwrap();

        assert_eq!(level.platform_of(IVec2::new(0, 3)), [] as [IVec2; 0]);
        assert_eq!(level.platform_of(IVec2::new(-1, 0)), [] as [IVec2; 0]);
        assert_eq!(level.platform_of(IVec2::new(0, 5)), [] as [IVec2; 0]);
        assert_eq!(level.platform_of(IVec2::new(0, -1)), [] as [IVec2; 0]);
        assert_eq!(level.platform_of(IVec2::new(6, 0)), [] as [IVec2; 0]);
    }

    #[test]
    fn given_two_legs_that_join_when_comparing_tiles_then_a_third_platform_stays_apart() {
        let level = Level::from_ascii("S......\n###....\n#.#.###").unwrap();
        let same = |a, b| level.same_platform(IVec2::from(a), IVec2::from(b));

        assert!(same((0, 0), (2, 0)));
        assert!(!same((0, 0), (4, 0)));
        assert!(!same((2, 1), (6, 0)));
    }

    #[test]
    fn given_every_level_when_comparing_two_tiles_then_same_platform_agrees_with_visiting_it() {
        // Una U, che si unisce solo in basso a destra, un'isola e una casella che tocca solo di spigolo.
        let level = Level::from_ascii("#.#.S#\n#.#.#.\n###...").unwrap();
        let tiles = || (-1..7).flat_map(|x| (-1..4).map(move |y| IVec2::new(x, y)));

        for a in tiles() {
            let platform = level.platform_of(a);
            for b in tiles() {
                assert_eq!(level.same_platform(a, b), platform.contains(&b), "{a} {b}");
            }
        }
    }
}
