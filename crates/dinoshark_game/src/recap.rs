//! Il riepilogo della sera (ADR 0055): con il dinoshark a letto, su tutto lo schermo compaiono uno
//! dopo l'altro i cibi mangiati e gli animaletti tornati buoni, ognuno con il suo numero, e sotto i
//! conti dall'inizio del gioco. Solo figure e cifre, senza una parola.
//!
//! Che cosa si vede e quando lo dice [`Show`], dove lo dice [`Layout`]: funzioni pure dei passi di
//! notte e dello schermo.

use bevy::prelude::*;
use dinoshark_core::{Food, Species, Tally};

use crate::anim::Frame;
use crate::art::Art;
use crate::critter::CRITTER_DRAWING;
use crate::day::{Day, NIGHT_TICKS, Paused, PlayerIntent, Totals};
use crate::map::MapInput;
use crate::numbers::{ICON_RATIO, Number, TotalsLine, WriteNumbers, width};
use crate::palette::RECAP_VEIL;
use crate::sound::{Chime, Cue};
use crate::touch::{EDGE, MAP_BUTTON_SIZE, SafeArea, Screen};
use crate::view::DINOSHARK_SIZE;

/// Il passo di notte in cui cala il velo: prima si guarda il dinoshark che si infila a letto.
pub const VEIL_TICK: u32 = 100;
/// Quanto ci mette il velo a calare.
const VEIL_TICKS: u32 = 30;
/// Quando compaiono i cartelli.
pub const BOARD_TICK: u32 = VEIL_TICK + 15;
/// Quando compare la prima figura.
pub const FIRST_TICK: u32 = VEIL_TICK + 35;
/// Quanto passa tra una figura e la successiva, più [`COUNT_TICKS`] per ogni unità dopo la prima.
pub const ITEM_TICKS: u32 = 16;
pub const COUNT_TICKS: u32 = 7;
/// Quanto ci mette a salire ognuno dei due conti dall'inizio del gioco.
pub const TOTAL_TICKS: u32 = 45;
/// Quanto resta tutto da guardare, prima del mattino.
pub const HOLD_TICKS: u32 = 240;
/// Quanto dura il saltello di una figura che compare.
pub const POP_TICKS: u32 = 12;
/// Finito il riepilogo, una pressione conta solo dopo un attimo: chi preme due volte di fila vede
/// comunque i conti.
pub const REST_TICKS: u32 = 40;
/// Sopra il gioco e sotto la cornice, i comandi touch e la mappa.
const RECAP_Z: f32 = 400.0;

/// Una figura della giornata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Food(Food),
    Critter(Species),
}

/// Una figura, quante volte e a che passo compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub item: Item,
    pub count: u32,
    pub at: u32,
}

/// Il riepilogo di una giornata: che cosa compare e quando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Show {
    pub entries: Vec<Entry>,
    /// Quando cominciano a salire il conto dei cibi e quello degli animaletti.
    pub foods_at: u32,
    pub critters_at: u32,
    /// Quando si vede tutto.
    pub complete: u32,
}

impl Show {
    /// Il riepilogo per i conti di `today`: prima i cibi, poi gli animaletti.
    #[must_use]
    pub fn new(today: &Tally) -> Self {
        let foods = Food::ALL.map(|food| (Item::Food(food), today.food(food)));
        let critters = Species::ALL.map(|species| (Item::Critter(species), today.critter(species)));
        let mut at = FIRST_TICK;
        let entries = foods
            .into_iter()
            .chain(critters)
            .filter(|(_, count)| *count > 0)
            .map(|(item, count)| {
                let entry = Entry { item, count, at };
                at += ITEM_TICKS + COUNT_TICKS * (count - 1);
                entry
            })
            .collect();
        let critters_at = at + TOTAL_TICKS;
        Self {
            entries,
            foods_at: at,
            critters_at,
            complete: critters_at + TOTAL_TICKS,
        }
    }

    /// Quanti passi dura la notte, dal letto al risveglio.
    #[must_use]
    pub fn night(&self) -> u32 {
        (self.complete + HOLD_TICKS).max(NIGHT_TICKS)
    }

    /// Dove salta la notte se si preme al passo `ticks`: la prima volta mostra subito tutto, poi
    /// arriva il mattino. Finché il dinoshark si sistema nel letto le pressioni non contano.
    #[must_use]
    pub fn skip(&self, ticks: u32) -> Option<u32> {
        if ticks < FIRST_TICK {
            None
        } else if ticks < self.complete {
            Some(self.complete)
        } else if ticks < self.complete + REST_TICKS {
            None
        } else {
            // L'ultimo passo lo fa la giornata, che così si completa come sempre.
            Some(self.night() - 1)
        }
    }

    /// I suoni dei passi dopo `last` fino a `now`; se sono più d'uno, perché si è saltato avanti,
    /// solo l'ultimo.
    #[must_use]
    pub fn chime(&self, last: u32, now: u32) -> Option<Cue> {
        let items = self.entries.iter().map(|entry| {
            let cue = match entry.item {
                Item::Food(food) => Cue::Eat(food.color()),
                Item::Critter(_) => Cue::Purify,
            };
            (entry.at, cue)
        });
        items
            .chain([(self.foods_at, Cue::Plate), (self.critters_at, Cue::Purify)])
            .rfind(|(at, _)| (last + 1..=now).contains(at))
            .map(|(_, cue)| cue)
    }
}

/// Il numero di una figura comparsa da `since` passi: sale di uno alla volta fino a `count`.
#[must_use]
pub fn counted(count: u32, since: u32) -> u32 {
    (1 + since / COUNT_TICKS).min(count)
}

/// Il conto dall'inizio del gioco, che in [`TOTAL_TICKS`] passi sale da `before` ad `after`.
#[must_use]
pub fn climbed(before: u32, after: u32, since: u32) -> u32 {
    let more = u64::from(after - before) * u64::from(since.min(TOTAL_TICKS));
    // Mai più di `after`, quindi ci sta sempre.
    before + u32::try_from(more / u64::from(TOTAL_TICKS)).unwrap_or(0)
}

/// La scala di una figura `ticks` passi dopo essere comparsa: cresce, supera la misura e torna
/// giusta.
#[must_use]
pub fn pop_scale(ticks: u32) -> f32 {
    if ticks >= POP_TICKS {
        return 1.0;
    }
    #[allow(clippy::cast_precision_loss)]
    let t = ticks as f32 / POP_TICKS as f32;
    // Una molla smorzata: 0 all'inizio, un po' più di 1 a metà, 1 alla fine.
    1.0 - (1.0 - t) * (std::f32::consts::PI * 1.5 * t).cos()
}

/// Un cartello: centro e misura, in punti dello schermo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Board {
    pub center: Vec2,
    pub size: Vec2,
}

/// Dove sta ogni cosa, in punti dello schermo.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub today: Board,
    pub total: Board,
    pub sun: Vec2,
    pub sun_size: f32,
    /// Il lato delle figure della giornata; di ognuna, il centro della figura e dove comincia il
    /// numero.
    pub picture: f32,
    pub cells: Vec<(Vec2, Vec2)>,
    pub line: TotalsLine,
}

/// Lo spazio tra il bordo sicuro dello schermo e i cartelli, in punti.
const MARGIN: f32 = 14.0;
/// L'altezza di un numero rispetto alla sua figura, e lo spazio che la figura prende: più larga che
/// alta, perché ci stia anche un animaletto. Un cibo, quadrato, sta accostato al numero.
const NUMBER_SHARE: f32 = 0.72;
const PICTURE_WIDTH: f32 = 1.36;
const FOOD_CENTER: f32 = 0.78;
/// Lo spazio tra le figure, rispetto al loro lato.
const CELL_GAP: Vec2 = Vec2::new(0.22, 0.16);
/// La misura più grande di una figura e quella del cartello di sotto, rispetto all'altezza a
/// disposizione, e il bordo dei cartelli rispetto alla loro altezza più grande.
const PICTURE_SHARE: f32 = 0.26;
const TOTAL_SHARE: f32 = 0.24;
const PADDING_SHARE: f32 = 0.07;
/// Quanto il sole sporge dal cartello: fino al sorriso.
const SUN_OUT: f32 = 0.72;

impl Layout {
    /// I cartelli più grandi che stanno nello schermo sicuro, lontano dal pulsante della mappa.
    #[must_use]
    pub fn new(screen: &Screen, show: &Show, totals: &Tally) -> Self {
        let safe = screen.safe;
        let beside = EDGE + MAP_BUTTON_SIZE + MARGIN;
        // Su uno schermo largo i cartelli stanno accanto al pulsante, su uno alto sotto.
        let (side, top) = if screen.size.x > screen.size.y {
            (beside, MARGIN)
        } else {
            (MARGIN, beside)
        };
        let from = Vec2::new(safe.left + side, safe.top + top);
        let to = screen.size - Vec2::new(safe.right + side, safe.bottom + MARGIN);
        let room = to - from;
        // Le proporzioni seguono il lato corto: su uno schermo alto e stretto niente si allunga.
        let scale = room.y.min(room.x * 0.9);
        let padding = scale * PADDING_SHARE;
        let sun_size = scale * 0.2;
        let above = sun_size * SUN_OUT;
        let gap = padding * 0.6;
        let total_height = scale * TOTAL_SHARE;

        let inside = Vec2::new(
            room.x - 2.0 * padding,
            room.y - above - gap - total_height - 2.0 * padding,
        );
        let line = |center: Vec2| {
            let room = Vec2::new(inside.x, total_height - 1.1 * padding);
            TotalsLine::new(center, room, totals)
        };
        let grid = Grid::new(inside, scale * PICTURE_SHARE, show);
        let content = grid.size();
        let width = content.x.max(line(Vec2::ZERO).width).max(room.x * 0.6) + 2.0 * padding;
        let width = width.min(room.x);
        let today_height = content.y + 2.0 * padding;
        let height = above + today_height + gap + total_height;
        let middle = f32::midpoint(from.x, to.x);
        let start = f32::midpoint(from.y, to.y) - height / 2.0;
        let today = Board {
            center: Vec2::new(middle, start + above + today_height / 2.0),
            size: Vec2::new(width, today_height),
        };
        let total = Board {
            center: Vec2::new(middle, start + height - total_height / 2.0),
            size: Vec2::new(width, total_height),
        };
        Self {
            sun: Vec2::new(middle, start + sun_size / 2.0),
            sun_size,
            picture: grid.picture,
            cells: grid.cells(today.center, show),
            line: line(total.center),
            today,
            total,
        }
    }
}

/// Le figure della giornata in righe e colonne.
struct Grid {
    count: usize,
    columns: usize,
    picture: f32,
    /// Quanto è larga una figura con il suo numero, rispetto al lato della figura.
    cell: f32,
}

#[allow(clippy::cast_precision_loss, reason = "le figure sono poche")]
impl Grid {
    /// La disposizione con le figure più grandi, fino a `largest`, che sta in `room`.
    fn new(room: Vec2, largest: f32, show: &Show) -> Self {
        let numbers = show.entries.iter().map(|entry| width(entry.count));
        let count = show.entries.len();
        // Senza figure c'è il dinoshark, largo una volta e mezza la sua altezza.
        let cell = numbers
            .reduce(f32::max)
            .map_or(DINOSHARK_SIZE.x / DINOSHARK_SIZE.y, |widest| {
                PICTURE_WIDTH + NUMBER_SHARE * widest
            });
        let grid = |columns: usize| Self {
            count,
            columns,
            picture: 1.0,
            cell,
        };
        let fitted = |columns: usize| {
            let unit = grid(columns).size();
            let picture = (room.x / unit.x).min(room.y / unit.y).min(largest);
            Self {
                picture,
                ..grid(columns)
            }
        };
        (2..=count).map(fitted).fold(fitted(1), |best, one| {
            // A parità di grandezza, meno righe.
            if one.picture >= best.picture {
                one
            } else {
                best
            }
        })
    }

    fn rows(&self) -> usize {
        self.count.div_ceil(self.columns).max(1)
    }

    fn step(&self) -> Vec2 {
        (Vec2::new(self.cell, 1.0) + CELL_GAP) * self.picture
    }

    fn size(&self) -> Vec2 {
        Vec2::new(self.columns as f32, self.rows() as f32) * self.step() - CELL_GAP * self.picture
    }

    /// Di ogni figura, il centro e dove comincia il numero; l'ultima riga è centrata.
    fn cells(&self, center: Vec2, show: &Show) -> Vec<(Vec2, Vec2)> {
        let entries = show.entries.iter().enumerate();
        entries
            .map(|(index, entry)| {
                let (row, column) = (index / self.columns, index % self.columns);
                let in_row = (self.count - row * self.columns).min(self.columns);
                let from_middle = |at: usize, of: usize| at as f32 - (of as f32 - 1.0) / 2.0;
                let cell = center
                    + Vec2::new(from_middle(column, in_row), from_middle(row, self.rows()))
                        * self.step();
                let left = cell.x - self.cell * self.picture / 2.0;
                let picture = match entry.item {
                    Item::Food(_) => FOOD_CENTER,
                    Item::Critter(_) => PICTURE_WIDTH / 2.0,
                };
                let picture = left + picture * self.picture;
                let number = left + PICTURE_WIDTH * self.picture;
                (Vec2::new(picture, cell.y), Vec2::new(number, cell.y))
            })
            .collect()
    }
}

/// Un pezzo del riepilogo disegnato.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecapPart {
    Veil,
    Today,
    Total,
    /// Il sole, sul cartello di oggi.
    Sun,
    /// Il dinoshark, nelle giornate senza niente da contare.
    Dinoshark,
    /// La figura `0` di [`Show::entries`] e il suo numero.
    Picture(usize),
    Count(usize),
    Basket,
    Heart,
    AllFoods,
    AllCritters,
}

/// Come appare un pezzo: centro (dei numeri, il bordo sinistro) e misura in punti dello schermo,
/// scala e trasparenza.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub at: Vec2,
    pub size: Vec2,
    pub scale: f32,
    pub alpha: f32,
}

/// Come appare un pezzo dopo `ticks` passi di notte.
#[must_use]
pub fn look(part: RecapPart, show: &Show, layout: &Layout, screen: &Screen, ticks: u32) -> Look {
    let popping = |at: Vec2, size: Vec2, since: u32| Look {
        at,
        size,
        scale: ticks.checked_sub(since).map_or(0.0, pop_scale),
        alpha: 1.0,
    };
    let line = &layout.line;
    let icon = Vec2::new(ICON_RATIO, 1.0) * line.icon;
    let picture = layout.picture;
    match part {
        RecapPart::Veil => {
            #[allow(clippy::cast_precision_loss)]
            let fallen = ticks.saturating_sub(VEIL_TICK) as f32 / VEIL_TICKS as f32;
            Look {
                at: screen.size / 2.0,
                size: screen.size,
                scale: 1.0,
                alpha: fallen.min(1.0),
            }
        }
        RecapPart::Today => popping(layout.today.center, layout.today.size, BOARD_TICK),
        RecapPart::Total => popping(layout.total.center, layout.total.size, BOARD_TICK),
        RecapPart::Sun => popping(layout.sun, Vec2::splat(layout.sun_size), BOARD_TICK),
        RecapPart::Dinoshark => popping(
            layout.today.center,
            DINOSHARK_SIZE / DINOSHARK_SIZE.y * picture,
            FIRST_TICK,
        ),
        RecapPart::Picture(index) => {
            let size = match show.entries[index].item {
                Item::Food(_) => Vec2::splat(picture),
                Item::Critter(_) => CRITTER_DRAWING / CRITTER_DRAWING.y * picture,
            };
            popping(layout.cells[index].0, size, show.entries[index].at)
        }
        RecapPart::Count(index) => popping(
            layout.cells[index].1,
            Vec2::splat(picture * NUMBER_SHARE),
            show.entries[index].at,
        ),
        RecapPart::Basket => popping(line.basket, icon, BOARD_TICK),
        RecapPart::Heart => popping(line.heart, icon, BOARD_TICK),
        RecapPart::AllFoods => popping(line.foods, Vec2::splat(line.number), BOARD_TICK),
        RecapPart::AllCritters => popping(line.critters, Vec2::splat(line.number), BOARD_TICK),
    }
}

/// Il numero che si legge su un pezzo dopo `ticks` passi, se è un numero. `before` sono i conti di
/// stamattina, `after` quelli di stasera.
#[must_use]
pub fn reading(
    part: RecapPart,
    show: &Show,
    (before, after): (&Tally, &Tally),
    ticks: u32,
) -> Option<u32> {
    match part {
        RecapPart::Count(index) => {
            let entry = show.entries[index];
            Some(counted(entry.count, ticks.saturating_sub(entry.at)))
        }
        RecapPart::AllFoods => Some(climbed(
            before.all_foods(),
            after.all_foods(),
            ticks.saturating_sub(show.foods_at),
        )),
        RecapPart::AllCritters => Some(climbed(
            before.all_critters(),
            after.all_critters(),
            ticks.saturating_sub(show.critters_at),
        )),
        _ => None,
    }
}

/// Il riepilogo è sullo schermo.
#[must_use]
pub fn on_stage(day: &Day) -> bool {
    day.simulation.day_over() && day.night_ticks >= VEIL_TICK
}

/// Il contenitore del riepilogo, figlio della telecamera.
#[derive(Component, Debug)]
pub struct RecapRoot;

/// Mostra il riepilogo della sera.
pub struct RecapPlugin;

impl Plugin for RecapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Totals>()
            .init_resource::<Paused>()
            .init_resource::<SafeArea>()
            .add_message::<Chime>()
            .add_systems(
                Update,
                (
                    skip_ahead.run_if(resource_exists::<Touches>),
                    (raise_recap, draw_recap.in_set(WriteNumbers), ring).chain(),
                )
                    .chain()
                    .run_if(resource_exists::<Day>),
            );
    }
}

/// Un salto, un tocco o un clic mandano avanti il riepilogo.
fn skip_ahead(
    input: MapInput,
    intent: Res<PlayerIntent>,
    paused: Res<Paused>,
    mut jumping: Local<bool>,
    mut day: ResMut<Day>,
) {
    let jumped = intent.0.jump && !*jumping;
    *jumping = intent.0.jump;
    if paused.0 || !day.simulation.day_over() || !(jumped || input.tapped_scene()) {
        return;
    }
    let show = Show::new(&Tally::of_day(&day.simulation));
    if let Some(ticks) = show.skip(day.night_ticks) {
        day.night_ticks = ticks;
    }
}

/// Fa nascere il riepilogo quando cala il velo, e lo toglie al risveglio. Con la mappa aperta non si
/// vede.
fn raise_recap(
    mut commands: Commands,
    day: Res<Day>,
    art: Res<Art>,
    paused: Res<Paused>,
    mut roots: Query<(Entity, &mut Visibility), With<RecapRoot>>,
    camera: Single<Entity, With<Camera2d>>,
) {
    if !on_stage(&day) {
        for (root, _) in &roots {
            commands.entity(root).despawn();
        }
        return;
    }
    if !roots.is_empty() {
        for (_, mut visibility) in &mut roots {
            visibility.set_if_neq(if paused.0 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
        return;
    }
    let show = Show::new(&Tally::of_day(&day.simulation));
    let root = commands
        .spawn((
            RecapRoot,
            Transform::from_xyz(0.0, 0.0, RECAP_Z),
            Visibility::Inherited,
            ChildOf(*camera),
        ))
        .id();
    let mut sprite = |part: RecapPart, sprite: Sprite, z: f32| {
        commands.spawn((
            part,
            sprite,
            Transform::from_xyz(0.0, 0.0, z),
            ChildOf(root),
        ));
    };
    sprite(
        RecapPart::Veil,
        Sprite::from_color(RECAP_VEIL, Vec2::ONE),
        0.0,
    );
    // Il sole spunta da dietro il cartello.
    sprite(
        RecapPart::Sun,
        Sprite::from_image(art.score_sun.clone()),
        1.0,
    );
    sprite(RecapPart::Today, board(art.board_today.clone()), 2.0);
    sprite(RecapPart::Total, board(art.board_total.clone()), 2.0);
    sprite(
        RecapPart::Basket,
        Sprite::from_image(art.basket.clone()),
        3.0,
    );
    sprite(RecapPart::Heart, Sprite::from_image(art.heart.clone()), 3.0);
    if show.entries.is_empty() {
        let dinoshark = Sprite::from_image(art.frame(Frame::Stand));
        sprite(RecapPart::Dinoshark, dinoshark, 3.0);
    }
    for (index, entry) in show.entries.iter().enumerate() {
        let image = match entry.item {
            Item::Food(food) => art.food(food, 0),
            Item::Critter(species) => art.critter(species, false, 0),
        };
        sprite(RecapPart::Picture(index), Sprite::from_image(image), 3.0);
    }
    let counts = (0..show.entries.len()).map(RecapPart::Count);
    for part in counts.chain([RecapPart::AllFoods, RecapPart::AllCritters]) {
        commands.spawn((
            part,
            Number {
                value: 0,
                height: 0.0,
            },
            Transform::from_xyz(0.0, 0.0, 4.0),
            ChildOf(root),
        ));
    }
}

/// Un cartello: gli angoli restano interi, il resto si allarga.
fn board(image: Handle<Image>) -> Sprite {
    Sprite {
        image,
        image_mode: SpriteImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(BOARD_CORNER),
            ..default()
        }),
        ..default()
    }
}

/// Il lato dei cartelli e i loro angoli, 256 e 40 unità del disegno, in pixel.
const BOARD_SIDE: f32 = 512.0;
const BOARD_CORNER: f32 = 80.0;

fn draw_recap(
    day: Res<Day>,
    totals: Res<Totals>,
    window: Single<&Window>,
    safe: Res<SafeArea>,
    mut parts: Query<(
        &RecapPart,
        &mut Transform,
        Option<&mut Sprite>,
        Option<&mut Number>,
    )>,
) {
    if parts.is_empty() {
        return;
    }
    let today = Tally::of_day(&day.simulation);
    let after = totals.0.plus(&today);
    let show = Show::new(&today);
    let screen = Screen::new(window.size(), *safe);
    let layout = Layout::new(&screen, &show, &after);
    let ticks = day.night_ticks;
    for (part, mut transform, sprite, number) in &mut parts {
        let look = look(*part, &show, &layout, &screen, ticks);
        let at = screen.to_view(look.at);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        transform.scale = Vec3::new(look.scale, look.scale, 1.0);
        let size = look.size * screen.tiles_per_point();
        if let Some(mut sprite) = sprite {
            sprite.custom_size = Some(size);
            if let SpriteImageMode::Sliced(slicer) = &mut sprite.image_mode {
                // I due cartelli hanno lo stesso bordo, anche se uno è molto più alto.
                slicer.max_corner_scale =
                    layout.total.size.y * screen.tiles_per_point() / BOARD_SIDE;
            }
            if *part == RecapPart::Veil {
                sprite.color = RECAP_VEIL.with_alpha(RECAP_VEIL.alpha() * look.alpha);
            }
        }
        let value = reading(*part, &show, (&totals.0, &after), ticks);
        if let Some((mut number, value)) = number.zip(value) {
            number.set_if_neq(Number {
                value,
                height: size.y,
            });
        }
    }
}

/// Ogni figura che compare suona come quando la si è presa.
fn ring(day: Res<Day>, mut last: Local<u32>, mut chimes: MessageWriter<Chime>) {
    let now = day.night_ticks;
    let before = std::mem::replace(&mut *last, now);
    if now > before {
        let show = Show::new(&Tally::of_day(&day.simulation));
        chimes.write_batch(show.chime(before, now).map(Chime));
    }
}

#[cfg(test)]
mod tests;
