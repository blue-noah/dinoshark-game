//! La posa del dinoshark, con le regole del gioco: in aria sale o cade, a terra cammina al passo della
//! strada fatta o respira da fermo.

/// Le pose nel foglio, nell'ordine dell'Amiga.
const STAND: u8 = 0;
const WALK: u8 = 2;
const STEPS: u8 = 8;
const JUMP: u8 = 10;
const FALL: u8 = 11;
/// La strada di un ciclo di otto passi: 1,4 caselle, 45 punti.
const STRIDE: u8 = 45;

/// Che cosa fa il dinoshark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Going {
    Up,
    Down,
    Walking,
    Still,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Gait {
    last: i16,
    /// La strada nel ciclo in corso, in punti.
    walked: u8,
}

impl Gait {
    /// La posa quando il dinoshark è al punto `x` e fa `going`, al tempo `time` in quadri.
    pub fn pose(&mut self, x: i16, going: Going, time: u8) -> u8 {
        // Un salto lontano, come il ritorno alla partenza, vale al più un ciclo.
        let moved = (x - self.last).unsigned_abs().min(u16::from(STRIDE));
        self.last = x;
        #[allow(clippy::cast_possible_truncation)]
        let walked = self.walked + moved as u8;
        self.walked = if walked >= STRIDE {
            walked - STRIDE
        } else {
            walked
        };
        match going {
            Going::Up => JUMP,
            Going::Down => FALL,
            // Un passo ogni 45/8 di punto: 11/64 di passo a punto.
            #[allow(clippy::cast_possible_truncation)]
            Going::Walking => WALK + ((u16::from(self.walked) * 11) >> 6) as u8 % STEPS,
            Going::Still => STAND + (time >> 6 & 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_walk_when_choosing_the_pose_then_the_eight_steps_follow_one_another() {
        let mut gait = Gait::default();
        let mut seen = Vec::new();
        for x in 0..90 {
            seen.push(gait.pose(x, Going::Walking, 0));
        }
        seen.dedup();

        assert_eq!(seen, [2, 3, 4, 5, 6, 7, 8, 9, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn given_the_dinoshark_still_or_in_the_air_when_choosing_the_pose_then_the_road_does_not_matter()
     {
        let mut gait = Gait::default();

        assert_eq!(gait.pose(7, Going::Up, 0), JUMP);
        assert_eq!(gait.pose(2000, Going::Down, 0), FALL);
        assert_eq!(gait.pose(0, Going::Still, 0), 0);
        assert_eq!(gait.pose(0, Going::Still, 64), 1);
    }
}
