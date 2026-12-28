//! Generato da `make art` con `amiga/artgen` dagli SVG del gioco: non modificare a mano.
//!
//! Un carattere per punto: `.` è trasparente, `1`, `2`, ... il colore in quella posizione
//! della tavolozza del disegno.

/// I colori del dinoshark, negli sprite agganciati da 0 a 3.
pub const DINOSHARK_COLORS: [u32; 7] = [
    0x1F_2A44, 0x3D_5A80, 0x73_97BF, 0x8F_B3D9, 0xEA_F2F8, 0xF4_A6B4, 0xFF_FFFF,
];

/// Il dinoshark, `dinoshark/stand.svg`.
pub const DINOSHARK_STAND: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    ".....................",
    "..2....222444222.....",
    "..2..2244444442772...",
    "..24244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..22244455225555511..",
    "..2..2445533555552...",
    "......22452255552....",
    "......23442222244....",
    "......23442.23244....",
    ".......222...2222....",
];

/// Il dinoshark, `dinoshark/breathe.svg`.
pub const DINOSHARK_BREATHE: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    "..2..................",
    "..2....222444222.....",
    "..22.2244444442772...",
    "..24244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..22244455225555511..",
    ".2...2445533555552...",
    "......22452255552....",
    "......23442222244....",
    "......23442.23244....",
    ".......222...2222....",
];

/// Il dinoshark, `dinoshark/walk_0.svg`.
pub const DINOSHARK_WALK_0: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    "..2..................",
    "..2....222444222.....",
    "..22.2244444442772...",
    "..24244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..22244455225555511..",
    ".2...2445533555552...",
    ".....222252255552....",
    ".....233244222442....",
    ".....2322442.244.....",
    "......2..22...22.....",
];

/// Il dinoshark, `dinoshark/walk_1.svg`.
pub const DINOSHARK_WALK_1: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    ".....................",
    "..2....222444222.....",
    "..2..2244444442772...",
    "..24244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..22244455225555511..",
    "..2..2445533555552...",
    "......22452255554....",
    "......23442222244....",
    "......22442.23242....",
    "........22...22......",
];

/// Il dinoshark, `dinoshark/walk_2.svg`.
pub const DINOSHARK_WALK_2: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    ".....................",
    ".2.....222444222.....",
    "..2..2244444442772...",
    "..22244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..24244455225555511..",
    "..22.2445533555552...",
    "......22452255554....",
    ".......24422222442...",
    ".......242.233.242...",
    "........2...22..2....",
];

/// Il dinoshark, `dinoshark/walk_3.svg`.
pub const DINOSHARK_WALK_3: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    ".....................",
    "..2....222444222.....",
    "..2..2244444442772...",
    "..24244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..22244455225555511..",
    "..2..2445533555552...",
    "......22452255552....",
    "......23442222244....",
    "......23242..2244....",
    ".......22......22....",
];

/// Il dinoshark, `dinoshark/jump.svg`.
pub const DINOSHARK_JUMP: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    "...2.................",
    "...2...222444222.....",
    "...222244444442772...",
    "...4244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..42444445555555644..",
    ".22.244455225555511..",
    ".....2455533555552...",
    ".....224452255552....",
    ".....33442222244.....",
    "......222...2222.....",
    ".....................",
];

/// Il dinoshark, `dinoshark/fall.svg`.
pub const DINOSHARK_FALL: [&str; 16] = [
    ".....................",
    ".....................",
    ".....................",
    ".....................",
    ".......222444222.....",
    ".2...2244444442772...",
    "..2.244444444477122..",
    "..24444444444227122..",
    "..24444444444242244..",
    "..24444445555555644..",
    "..24244455225555511..",
    "..22.2445533555552...",
    "..2...222522555542...",
    "......232422222442...",
    "......23244..23242...",
    ".......2222...222....",
];

/// I tre colori di `critters/crab.svg`.
pub const CRAB_COLORS: [u32; 3] = [0x7A_2E1F, 0xFF_7A59, 0xFF_FFFF];
/// Il disegno di `critters/crab.svg`.
pub const CRAB: [&str; 16] = [
    "................",
    "................",
    "................",
    "......1..11.....",
    ".....3311331....",
    "..1..3311311.1..",
    ".121..1..11.121.",
    ".121..1..1..121.",
    ".12111222211121.",
    "...1222222221...",
    "...2222222222...",
    "..122222222221..",
    "...1222112221...",
    "....12222221....",
    "...1.111111.1...",
    ".....1....1.....",
];

/// I tre colori di `critters/crab_demon.svg`.
pub const CRAB_DEMON_COLORS: [u32; 3] = [0x1E_0B2E, 0x6A_2FA0, 0xFF_D23F];
/// Il disegno di `critters/crab_demon.svg`.
pub const CRAB_DEMON: [&str; 16] = [
    "................",
    "................",
    "................",
    "......1..11.....",
    ".....1111111....",
    "..1..3211321.1..",
    ".121..1..11.121.",
    ".121..1..1..121.",
    ".12121222212121.",
    "...1122222211...",
    "...2222222222...",
    "..122222222221..",
    "...1222332221...",
    "....12222221....",
    "...1.111111.1...",
    "...1.1....1.1...",
];

/// I tre colori di `critters/snail.svg`.
pub const SNAIL_COLORS: [u32; 3] = [0x5A_4A1E, 0xFF_9EC4, 0xF2_D16B];
/// Il disegno di `critters/snail.svg`.
pub const SNAIL: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....12211......",
    "...1222222111.1.",
    "...1222222211111",
    "...2222222211.1.",
    "..12222222211...",
    "...222222221.1..",
    "...122222221131.",
    "...122222211333.",
    "..1111221111333.",
    ".13333333333331.",
    ".11111111111111.",
];

/// I tre colori di `critters/snail_demon.svg`.
pub const SNAIL_DEMON_COLORS: [u32; 3] = [0x1E_0B2E, 0x4B_1F73, 0x8A_7A9E];
/// Il disegno di `critters/snail_demon.svg`.
pub const SNAIL_DEMON: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....12211.1..1.",
    "...1222222111111",
    "...1222222211131",
    "...2222323211.1.",
    "..12223222211...",
    "...22222223111..",
    "...122222221131.",
    "...122222311333.",
    "..1111231111333.",
    ".13333333333333.",
    ".11111111111111.",
];

/// I tre colori di `critters/imp.svg`.
pub const IMP_COLORS: [u32; 3] = [0x9A_7A5A, 0xFF_F4E6, 0xF2_C94C];
/// Il disegno di `critters/imp.svg`.
pub const IMP: [&str; 16] = [
    "................",
    "................",
    ".....333333.....",
    ".....3....3.....",
    "111....33....111",
    ".21..........12.",
    ".121..1111..121.",
    "..121122221121..",
    "....12222221....",
    "....12222121....",
    "....122222212...",
    "....12222211....",
    ".....222222.....",
    ".....112211.....",
    "......2112......",
    "......1..1......",
];

/// I tre colori di `critters/imp_demon.svg`.
pub const IMP_DEMON_COLORS: [u32; 3] = [0x6B_1730, 0xE2_364F, 0xFF_D23A];
/// Il disegno di `critters/imp_demon.svg`.
pub const IMP_DEMON: [&str; 16] = [
    "................",
    "................",
    "................",
    ".............1..",
    ".11..1....1111..",
    ".111.11...1111..",
    "..11111111111...",
    "..11112222111...",
    "...1122222211...",
    "....122312211...",
    "..1.12222221....",
    ".11.12222221....",
    "..1.1222222.....",
    "...11112211.....",
    "......2112......",
    "......1..1......",
];

/// I tre colori di `critters/hedgehog.svg`.
pub const HEDGEHOG_COLORS: [u32; 3] = [0x9A_6640, 0x4A_2E1A, 0xF3_D9B1];
/// Il disegno di `critters/hedgehog.svg`.
pub const HEDGEHOG: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    ".......2........",
    ".....22222......",
    "...22111112.....",
    "...211111112....",
    "..2111111112....",
    "..21111112332...",
    ".2111111123332..",
    ".21111112333332.",
    "2211111123333332",
    ".211111123333332",
    ".21111112333322.",
    "..22222222222...",
];

/// I tre colori di `critters/hedgehog_demon.svg`.
pub const HEDGEHOG_DEMON_COLORS: [u32; 3] = [0x4B_1F73, 0x1E_0B2E, 0x8A_7A9E];
/// Il disegno di `critters/hedgehog_demon.svg`.
pub const HEDGEHOG_DEMON: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    ".....2.2........",
    ".....22222......",
    "...221111122....",
    "...2111111222.2.",
    "..2111111112..2.",
    "..2111111233222.",
    ".2111111123333..",
    ".21111112333332.",
    "2211111123333332",
    ".211111123333332",
    ".21111112333332.",
    "..22222222222...",
];

/// I tre colori di `critters/penguin.svg`.
pub const PENGUIN_COLORS: [u32; 3] = [0x1D_2540, 0xFF_FFFF, 0xE8_344E];
/// Il disegno di `critters/penguin.svg`.
pub const PENGUIN: [&str; 16] = [
    "................",
    ".......11.......",
    ".....111111.....",
    "....11111111....",
    "....11111121....",
    "...11111211111..",
    "...111122221111.",
    "...1111222211...",
    "...1333333333...",
    "..11131313111...",
    "..11132222221...",
    "..11132222221...",
    "..11112222211...",
    "....11222221....",
    "....11122211....",
    "....13111131....",
];

/// I tre colori di `critters/penguin_demon.svg`.
pub const PENGUIN_DEMON_COLORS: [u32; 3] = [0x1E_0B2E, 0x8A_7A9E, 0xFF_6A2B];
/// Il disegno di `critters/penguin_demon.svg`.
pub const PENGUIN_DEMON: [&str; 16] = [
    ".....1....1.....",
    "......111.1.....",
    ".....111111.....",
    "....11111111....",
    "....11111133....",
    "...11111211111..",
    "...111122221111.",
    "...1111222211...",
    "...1333333331...",
    "..11131111111...",
    "..11132222221...",
    "..11112222221...",
    "..11112222211...",
    "....11222221....",
    "....11122211....",
    "....12111121....",
];

/// I colori dello scenario, dall'1 dei bitplane in poi: lo 0 è il cielo.
pub const SCENERY_COLORS: [u32; 63] = [
    0x1F_6B2A, 0x23_449C, 0x2F_7D32, 0x34_1357, 0x3E_9B3A, 0x3F_8A32, 0x3F_A34A, 0x4A_7BE8,
    0x4B_8A1F, 0x4F_1C78, 0x4F_6FE0, 0x5A_4120, 0x5C_2382, 0x65_BDFF, 0x6C_C04A, 0x6E_4426,
    0x6F_CF3A, 0x75_D079, 0x7A_3DB5, 0x7A_4A6A, 0x7C_CF3C, 0x8C_1428, 0x8E_3FC4, 0x8E_D64A,
    0x9A_6640, 0x9B_D66A, 0x9C_1D4A, 0x9C_1F33, 0xA0_4ACB, 0xA3_221A, 0xA6_4FD6, 0xB0_7A4F,
    0xB5_5A0A, 0xB5_980F, 0xC0_6F1A, 0xC4_925F, 0xC9_8BB0, 0xD3_CBE6, 0xD5_9BFF, 0xD9_2B45,
    0xD9_9A12, 0xE0_303F, 0xE4_DEF2, 0xE5_262F, 0xE8_336E, 0xE8_384F, 0xEF_3B2D, 0xF1_9CC0,
    0xF2_445A, 0xF7_E8F0, 0xFC_9E47, 0xFF_8C1A, 0xFF_8E86, 0xFF_9A1F, 0xFF_A133, 0xFF_AD4D,
    0xFF_C928, 0xFF_D43B, 0xFF_D84A, 0xFF_E23D, 0xFF_F6D6, 0xFF_FBE6, 0xFF_FFFF,
];

/// `ground/beach/ground_00.svg`.
pub const GROUND_00: [&str; 16] = [
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwpwwwwwwwpwww",
    "wwwwpwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwpwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwppwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwpwwww",
    "wwwwppwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
];

/// `ground/beach/ground_01.svg`.
pub const GROUND_01: [&str; 16] = [
    "6666666666666666",
    "ffffffffffffffff",
    "ffffffffffffffff",
    "ffffffffffffffff",
    "6666666666666666",
    "AAAAAAAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwpwwww",
    "wwwwppwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
];

/// `ground/beach/ground_02.svg`.
pub const GROUND_02: [&str; 16] = [
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwpwwwwwwwpwwg",
    "wwwwpwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwpwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwppwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwpwwwg",
    "wwwwppwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
];

/// `ground/beach/ground_03.svg`.
pub const GROUND_03: [&str; 16] = [
    "66666666666666..",
    "ffffffffffffff6.",
    "fffffffffffffff6",
    "fffffffffffffff6",
    "6666666666666666",
    "AAAAAAAAAAAAAAA6",
    "AAAAAAAAAAAAAAAg",
    "AAAAAAAAAAAAAAAg",
    "AAAAAAAAAAAAAAAg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwpwwwg",
    "wwwwppwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
];

/// `ground/beach/ground_04.svg`.
pub const GROUND_04: [&str; 16] = [
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwpwwwwwwwpwww",
    "wwwwpwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwpwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwppwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwpwwww",
    "pppppppppppppppp",
    "pppppppppppppppp",
    "pppppppppppppppp",
    "gggggggggggggggg",
];

/// `ground/beach/ground_05.svg`.
pub const GROUND_05: [&str; 16] = [
    "6666666666666666",
    "ffffffffffffffff",
    "ffffffffffffffff",
    "ffffffffffffffff",
    "6666666666666666",
    "AAAAAAAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "wwwppwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwpwwww",
    "pppppppppppppppp",
    "pppppppppppppppp",
    "pppppppppppppppp",
    "gggggggggggggggg",
];

/// `ground/beach/ground_06.svg`.
pub const GROUND_06: [&str; 16] = [
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwpwwwwwwwpwwg",
    "wwwwpwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwpwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwppwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwpwwwg",
    "pppppppppppppppg",
    "pppppppppppppppg",
    "ppppppppppppppg.",
    "gggggggggggggg..",
];

/// `ground/beach/ground_07.svg`.
pub const GROUND_07: [&str; 16] = [
    "66666666666666..",
    "ffffffffffffff6.",
    "fffffffffffffff6",
    "fffffffffffffff6",
    "6666666666666666",
    "AAAAAAAAAAAAAAA6",
    "AAAAAAAAAAAAAAAg",
    "AAAAAAAAAAAAAAAg",
    "AAAAAAAAAAAAAAAg",
    "wwwppwwwwwwwwwwg",
    "wwwwwwwwwwwwwwwg",
    "wwwwwwwwwwwpwwwg",
    "pppppppppppppppg",
    "pppppppppppppppg",
    "ppppppppppppppg.",
    "gggggggggggggg..",
];

/// `ground/beach/ground_08.svg`.
pub const GROUND_08: [&str; 16] = [
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwpwwwwwwwpwww",
    "gwwwpwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwpwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwppwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwpwwww",
    "gwwwppwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
];

/// `ground/beach/ground_09.svg`.
pub const GROUND_09: [&str; 16] = [
    "..66666666666666",
    ".6ffffffffffffff",
    "6fffffffffffffff",
    "6fffffffffffffff",
    "6666666666666666",
    "6AAAAAAAAAAAAAAA",
    "gAAAAAAAAAAAAAAA",
    "gAAAAAAAAAAAAAAA",
    "gAAAAAAAAAAAAAAA",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwpwwww",
    "gwwwppwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
];

/// `ground/beach/ground_10.svg`.
pub const GROUND_10: [&str; 16] = [
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwpwwwwwwwpwwg",
    "gwwwpwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwpwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwppwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwpwwwg",
    "gwwwppwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
];

/// `ground/beach/ground_11.svg`.
pub const GROUND_11: [&str; 16] = [
    "..666666666666..",
    ".6ffffffffffff6.",
    "6ffffffffffffff6",
    "6ffffffffffffff6",
    "6666666666666666",
    "6AAAAAAAAAAAAAA6",
    "gAAAAAAAAAAAAAAg",
    "gAAAAAAAAAAAAAAg",
    "gAAAAAAAAAAAAAAg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwpwwwg",
    "gwwwppwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
];

/// `ground/beach/ground_12.svg`.
pub const GROUND_12: [&str; 16] = [
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwpwwwwwwwpwww",
    "gwwwpwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwpwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwppwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwpwwww",
    "gppppppppppppppp",
    "gppppppppppppppp",
    ".gpppppppppppppp",
    "..gggggggggggggg",
];

/// `ground/beach/ground_13.svg`.
pub const GROUND_13: [&str; 16] = [
    "..66666666666666",
    ".6ffffffffffffff",
    "6fffffffffffffff",
    "6fffffffffffffff",
    "6666666666666666",
    "6AAAAAAAAAAAAAAA",
    "gAAAAAAAAAAAAAAA",
    "gAAAAAAAAAAAAAAA",
    "gAAAAAAAAAAAAAAA",
    "gwwppwwwwwwwwwww",
    "gwwwwwwwwwwwwwww",
    "gwwwwwwwwwwpwwww",
    "gppppppppppppppp",
    "gppppppppppppppp",
    ".gpppppppppppppp",
    "..gggggggggggggg",
];

/// `ground/beach/ground_14.svg`.
pub const GROUND_14: [&str; 16] = [
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwpwwwwwwwpwwg",
    "gwwwpwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwpwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwppwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwpwwwg",
    "gppppppppppppppg",
    "gppppppppppppppg",
    ".gppppppppppppg.",
    "..gggggggggggg..",
];

/// `ground/beach/ground_15.svg`.
pub const GROUND_15: [&str; 16] = [
    "..666666666666..",
    ".6ffffffffffff6.",
    "6ffffffffffffff6",
    "6ffffffffffffff6",
    "6666666666666666",
    "6AAAAAAAAAAAAAA6",
    "gAAAAAAAAAAAAAAg",
    "gAAAAAAAAAAAAAAg",
    "gAAAAAAAAAAAAAAg",
    "gwwppwwwwwwwwwwg",
    "gwwwwwwwwwwwwwwg",
    "gwwwwwwwwwwpwwwg",
    "gppppppppppppppg",
    "gppppppppppppppg",
    ".gppppppppppppg.",
    "..gggggggggggg..",
];

/// `bridge.svg`.
pub const BRIDGE: [&str; 16] = [
    "################",
    "RRRRRRRRRRRRRRRR",
    "PPPPPPPPPPPPPPPP",
    "PPP#PPPPPPPPPPPP",
    "XXXXXXXXXXXXXXXX",
    "iiiiiiiiiiiiiiii",
    "eeeeeeeeeeeeeeee",
    "eeeeeeeeeeeeeeee",
    "DDDDDDDDDDDDDDDD",
    "ZZZZZZZZZZZZZZZZ",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// `bridge_end.svg`.
pub const BRIDGE_END: [&str; 16] = [
    "...#############",
    "...RRRRRRRRRRRRR",
    "...PPPPPPPPPPPPP",
    "...PPPPPPPPPPPPP",
    ".@@@@XXXXXXXXXXX",
    "@@@@@@Ciiiiiiiii",
    "@@@@@@@@Ceeeeeee",
    "HHHH@@@@@Ceeeeee",
    "HH@@@@@@@@@CDDDD",
    "C@@HHHHHHH@@ZZZZ",
    "CHHHHHHHHHHHC...",
    "CHHHCCCCCHHC....",
    ".CCC............",
    "................",
    "................",
    "................",
];

/// `bed.svg`.
pub const BED: [&str; 16] = [
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    ".kkBk.....................",
    ".kBBk.....................",
    ".kBBkkkk..................",
    ".kBkk@@@@k...........kBkk.",
    ".kBkk@@@@kkkkkkkkkkkkkkkk.",
    ".kkkOOkkkMMMOMMMMMMMMMMkk.",
    ".kkOOOOOkkMMMMMMMMMMMMMkk.",
    ".kkkOOOOOkkkkkkkkkkkkkkkk.",
    ".kBBkk..............kkBBk.",
    ".kBBk................kBBk.",
    "..kkk................kkk..",
];

/// `food/strawberry.svg`.
pub const FOOD_STRAWBERRY: [&str; 11] = [
    "...........",
    "...........",
    "....333....",
    "..sKK3KKs..",
    "..KXKKKKK..",
    "..KKKKKKK..",
    "..KKKKKKK..",
    "..sKKKKKs..",
    "...sKKKs...",
    "....sKs....",
    "...........",
];

/// `food/cherry.svg`.
pub const FOOD_CHERRY: [&str; 11] = [
    "...........",
    "......93f..",
    "...........",
    "...........",
    "...........",
    "...........",
    "..mEm.mEm..",
    ".mEEEmEEEm.",
    ".mEEEmEEEm.",
    "..mEm.mEE..",
    "...........",
];

/// `food/watermelon.svg`.
pub const FOOD_WATERMELON: [&str; 11] = [
    "...........",
    "...........",
    "...........",
    "...........",
    ".5NNNNNNN5.",
    ".5NNNNNNN5.",
    ".5ZNNNNNZ5.",
    ".15ZNNNZ51.",
    "..155Z551..",
    "....111....",
    "...........",
];

/// `food/red_apple.svg`.
pub const FOOD_RED_APPLE: [&str; 11] = [
    "...........",
    ".......3...",
    ".....g3f...",
    "..sGGGGGs..",
    ".sG@GGGGGs.",
    ".sG@GGGGGs.",
    ".sGGGGGGGs.",
    ".sGGGGGGGs.",
    "..GGGGGGG..",
    "...sssss...",
    "...........",
];

/// `food/tomato.svg`.
pub const FOOD_TOMATO: [&str; 11] = [
    "...........",
    "...........",
    ".....3.....",
    "...u333u...",
    "..LLLfLLL..",
    ".uLLLLLLLu.",
    ".LLLLLLLLL.",
    ".uLLLLLLLu.",
    "..LLLLLLL..",
    "...uLLLu...",
    "...........",
];

/// `food/red_pepper.svg`.
pub const FOOD_RED_PEPPER: [&str; 11] = [
    "...........",
    "...........",
    ".....5.....",
    "...II1II...",
    "..IIIIIII..",
    "..IIIIIII..",
    "..IIIIIII..",
    "..IIIIIII..",
    "..IIIIIII..",
    "...uIIIu...",
    "...........",
];

/// `food/radish.svg`.
pub const FOOD_RADISH: [&str; 11] = [
    "...........",
    "...3.3.....",
    "....33.3...",
    "....rrr....",
    "...JJJJJ...",
    "..rJJJJJr..",
    "..rJJJJJr..",
    "..rJJJJJr..",
    "...rJJJr...",
    "....r@r....",
    ".....r.....",
];

/// `food/pomegranate.svg`.
pub const FOOD_POMEGRANATE: [&str; 11] = [
    "...........",
    "....mmm....",
    "....mEm....",
    "...EEEEE...",
    "..EEEEEEE..",
    "..EEEEEEE..",
    ".mEEEEEEEm.",
    "..EEEEEEE..",
    "..mEEEEEm..",
    "...mEEEm...",
    "...........",
];

/// `food/orange.svg`.
pub const FOOD_ORANGE: [&str; 11] = [
    "...........",
    "......3f...",
    "...xSSSx...",
    "..xSSSSSx..",
    "..S@SSSSS..",
    ".xS@SSSSSx.",
    ".xSSSSSSSx.",
    "..SSSSSSS..",
    "..xSSSSSx..",
    "...xSSSx...",
    "...........",
];

/// `food/apricot.svg`.
pub const FOOD_APRICOT: [&str; 11] = [
    "...........",
    "......33...",
    "....z33....",
    "..zUUUUUz..",
    "..UUUUUPU..",
    ".zUUUUUPPz.",
    ".zUUUUUPPz.",
    ".zUUUUUPUz.",
    "..zUUUUUz..",
    "...zUzUz...",
    "...........",
];

/// `food/mandarin.svg`.
pub const FOOD_MANDARIN: [&str; 11] = [
    "...........",
    "...........",
    "......151..",
    "...xQQQ1...",
    "..QQQQQQQ..",
    ".xQ@QQQQQx.",
    ".QQQQQQQQQ.",
    ".xQQQQQQQx.",
    "..QQQQQQQ..",
    "...xQQQx...",
    "...........",
];

/// `food/carrot.svg`.
pub const FOOD_CARROT: [&str; 11] = [
    "...........",
    "...3.3.3...",
    "....333....",
    "...xQQQx...",
    "...xQQQx...",
    "....QQQ....",
    "....QQQ....",
    "....QQQ....",
    "....xQx....",
    ".....Q.....",
    ".....x.....",
];

/// `food/pumpkin.svg`.
pub const FOOD_PUMPKIN: [&str; 11] = [
    "...........",
    ".....c.....",
    ".....c.....",
    "..xxxTxxx..",
    ".xQQTTTQQx.",
    ".QQxTTTxQQ.",
    ".QQTTTTTQQ.",
    ".QQxTTTxQQ.",
    ".xQQTTTQQx.",
    "..xxxTxxx..",
    "...........",
];

/// `food/banana.svg`.
pub const FOOD_BANANA: [&str; 11] = [
    "...........",
    "...........",
    "..cc.......",
    "..Wy.......",
    "..WW.......",
    "..yW.......",
    "..yWW......",
    "...WWW.....",
    "....WWWWyy.",
    "......yyy..",
    "...........",
];

/// `food/pineapple.svg`.
pub const FOOD_PINEAPPLE: [&str; 11] = [
    "...........",
    "....333....",
    "....333....",
    ".....3.....",
    "...yVVVy...",
    "...VVFVV...",
    "..yVVVVVy..",
    "..yVFVFVy..",
    "...VVFVV...",
    "...yVVVy...",
    "....yyy....",
];

/// `food/lemon.svg`.
pub const FOOD_LEMON: [&str; 11] = [
    "...........",
    "...........",
    "......3....",
    "....YYYYy..",
    "...Y@YYYY..",
    ".yYYYYYYYY.",
    "..YYYYYYY..",
    "..yYYYYY...",
    "....yyy....",
    "...........",
    "...........",
];

/// `food/corn.svg`.
pub const FOOD_CORN: [&str; 11] = [
    "...........",
    ".....y.....",
    "....yWy....",
    "....WWW....",
    "...yWWWy...",
    "...yWWWy...",
    "..3WWWWW3..",
    "...fWWWf...",
    "...fWWWf...",
    "....3W3....",
    "...........",
];

/// `food/pear.svg`.
pub const FOOD_PEAR: [&str; 11] = [
    "...........",
    ".....g33...",
    "....yXy....",
    "....XXX....",
    "....XXX....",
    "...yXXXy...",
    "..yXXXXXy..",
    "..XXXXXXX..",
    "..XXXXXXX..",
    "..yXXXXXy..",
    "....yyy....",
];

/// `food/kiwi.svg`.
pub const FOOD_KIWI: [&str; 11] = [
    "...........",
    "...ccpcc...",
    "..clllllc..",
    ".clllllllc.",
    ".clllZlllc.",
    ".pllZZZllp.",
    ".clllZlllc.",
    ".clllllllc.",
    "..clllllc..",
    "...ccpcc...",
    "...........",
];

/// `food/broccoli.svg`.
pub const FOOD_BROCCOLI: [&str; 11] = [
    "...........",
    "....777....",
    "...7q777...",
    "..7777777..",
    ".171777171.",
    ".177111771.",
    "..171q171..",
    "....9q9....",
    "....9q9....",
    "....qqq....",
    ".....9.....",
];

/// `food/peas.svg`.
pub const FOOD_PEAS: [&str; 11] = [
    "...........",
    "...........",
    "...........",
    "...........",
    "...1167o11.",
    ".1oo6o6o71.",
    ".11676761..",
    "...........",
    "...........",
    "...........",
    "...........",
];

/// `food/green_apple.svg`.
pub const FOOD_GREEN_APPLE: [&str; 11] = [
    "...........",
    ".......3...",
    ".....g3f...",
    "..9ooooo9..",
    ".9o@ooooo9.",
    ".9o@ooooo9.",
    ".9ooooooo9.",
    ".9ooooooo9.",
    "..ooooooo..",
    "...99999...",
    "...........",
];

/// `food/cucumber.svg`.
pub const FOOD_CUCUMBER: [&str; 11] = [
    "...........",
    ".......11..",
    "......1771.",
    ".....77771.",
    "....77777..",
    "..177771...",
    ".177771....",
    ".17771.....",
    "..17.......",
    "...........",
    "...........",
];

/// `food/lime.svg`.
pub const FOOD_LIME: [&str; 11] = [
    "...........",
    "......3....",
    "...9hhh9...",
    "..9hhhhh9..",
    "..hffhhhh..",
    "..hhhhhhh..",
    "..hhhhhhh..",
    "..hhhhhhh..",
    "...hhhhh...",
    "....999....",
    "...........",
];

/// `food/blueberry.svg`.
pub const FOOD_BLUEBERRY: [&str; 11] = [
    "...........",
    "...........",
    "....282....",
    "...28882...",
    "...28882...",
    "..2888882..",
    ".288828882.",
    ".282828282.",
    "..8882888..",
    "...2...2...",
    "...........",
];

/// `food/plum.svg`.
pub const FOOD_PLUM: [&str; 11] = [
    "...........",
    "......3f3..",
    "....2b22...",
    "...bbbbb...",
    "..b@bbbbb..",
    "..b@bbbbb..",
    "..bbbbbbb..",
    "..bbbbbbb..",
    "..2bbbbb2..",
    "...2bbb2...",
    "...........",
];

/// `food/grapes.svg`.
pub const FOOD_GRAPES: [&str; 11] = [
    "...........",
    ".....g3f3..",
    "...vddvd...",
    "..dvvvvv...",
    "..vvvvvv...",
    ".vvvvvvvv..",
    "..vvvvvv...",
    "..dvvvvd...",
    "...vvvv....",
    "....vv.....",
    "....dd.....",
];

/// `food/eggplant.svg`.
pub const FOOD_EGGPLANT: [&str; 11] = [
    "...........",
    "...........",
    ".....ff....",
    "....33nnd..",
    "....nnnnn..",
    "...nnnnnn..",
    "..nnnnnnnd.",
    "..nnnnnnn..",
    "..dnnnnnn..",
    "...dnnnn...",
    "...........",
];

/// `food/fig.svg`.
pub const FOOD_FIG: [&str; 11] = [
    "...........",
    ".....3.....",
    "....dtd....",
    "....ttt....",
    "...dtttd...",
    "..dtttttd..",
    "..ttttttt..",
    "..ttttttt..",
    "..ttttttt..",
    "..dtttttd..",
    ".....d.....",
];

/// `food/blackberry.svg`.
pub const FOOD_BLACKBERRY: [&str; 11] = [
    "...........",
    "...........",
    "....343....",
    "...4djd4...",
    "...4j44j...",
    "...jjj44...",
    "...444jj...",
    "...4jj4d...",
    "...44jj4...",
    "....444....",
    "...........",
];

/// `food/purple_cabbage.svg`.
pub const FOOD_PURPLE_CABBAGE: [&str; 11] = [
    "...........",
    "....aaa....",
    "..aavvvaa..",
    "..nvvvvvn..",
    ".aannnnnaa.",
    ".nnnnnnnnn.",
    ".nnnnnnnnn.",
    ".annnnnnna.",
    "..nnnnnnn..",
    "...annna...",
    "...........",
];

/// Le caselle di terra, per lati liberi: 1 sopra, 2 a destra, 4 sotto, 8 a sinistra.
pub const GROUNDS: [&[&str; 16]; 16] = [
    &GROUND_00, &GROUND_01, &GROUND_02, &GROUND_03, &GROUND_04, &GROUND_05, &GROUND_06, &GROUND_07,
    &GROUND_08, &GROUND_09, &GROUND_10, &GROUND_11, &GROUND_12, &GROUND_13, &GROUND_14, &GROUND_15,
];

/// I cibi, nell'ordine di `Food::ALL`.
pub const FOODS: [&[&str; 11]; 31] = [
    &FOOD_STRAWBERRY,
    &FOOD_CHERRY,
    &FOOD_WATERMELON,
    &FOOD_RED_APPLE,
    &FOOD_TOMATO,
    &FOOD_RED_PEPPER,
    &FOOD_RADISH,
    &FOOD_POMEGRANATE,
    &FOOD_ORANGE,
    &FOOD_APRICOT,
    &FOOD_MANDARIN,
    &FOOD_CARROT,
    &FOOD_PUMPKIN,
    &FOOD_BANANA,
    &FOOD_PINEAPPLE,
    &FOOD_LEMON,
    &FOOD_CORN,
    &FOOD_PEAR,
    &FOOD_KIWI,
    &FOOD_BROCCOLI,
    &FOOD_PEAS,
    &FOOD_GREEN_APPLE,
    &FOOD_CUCUMBER,
    &FOOD_LIME,
    &FOOD_BLUEBERRY,
    &FOOD_PLUM,
    &FOOD_GRAPES,
    &FOOD_EGGPLANT,
    &FOOD_FIG,
    &FOOD_BLACKBERRY,
    &FOOD_PURPLE_CABBAGE,
];
