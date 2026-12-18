//! Punkty i prostokąty w pikselach logicznych, bez zależności od biblioteki UI.
//!
//! Zapis w RON (`min: (x: …, y: …)`) jest taki sam jak typów `emath` z wersji egui,
//! więc zapisane wcześniej położenia okien wczytują się bez zmian (design.md D5).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Pos2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub min: Pos2,
    pub max: Pos2,
}

pub const fn pos2(x: f32, y: f32) -> Pos2 {
    Pos2 { x, y }
}

pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl Vec2 {
    pub fn min(self, other: Vec2) -> Vec2 {
        vec2(self.x.min(other.x), self.y.min(other.y))
    }
}

impl Rect {
    pub fn from_min_size(min: Pos2, size: Vec2) -> Self {
        Self { min, max: pos2(min.x + size.x, min.y + size.y) }
    }

    #[cfg(test)]
    pub fn from_min_max(min: Pos2, max: Pos2) -> Self {
        Self { min, max }
    }

    pub fn size(&self) -> Vec2 {
        vec2(self.width(), self.height())
    }

    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zapis_zgodny_z_wersja_egui() {
        // Prostokąt tak, jak zapisywała go wersja egui (typ `emath::Rect`).
        let old = "(min:(x:830.0,y:256.0),max:(x:1730.0,y:676.0))";
        let r: Rect = ron::from_str(old).unwrap();
        assert_eq!(r, Rect::from_min_size(pos2(830.0, 256.0), vec2(900.0, 420.0)));
        assert_eq!(ron::to_string(&r).unwrap(), old);
    }
}
