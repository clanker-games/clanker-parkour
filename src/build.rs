//! Sets parts by where they begin and end, in a frame of its own: what the home and the
//! training places are made with. The areas have a `Build` of theirs, which names what
//! is on them too.

use engine::prelude::*;

use crate::town::{Form, Part};

/// From where to where along one line.
pub type Span = (f32, f32);

/// A hole in a wall: from where to where along it, and from how high to how high.
pub type Hole = (Span, Span);

pub struct Maker<'a> {
    pub parts: &'a mut Vec<Part>,
    /// Where its own zero is, and the way its y goes, 1 for the scene's and −1 for back.
    pub at: Vec3,
    pub flip: f32,
    pub tag: &'static str,
}

impl Maker<'_> {
    pub fn place(&self, at: Vec3) -> Vec3 {
        self.at + vec3(at.x, at.y * self.flip, at.z)
    }

    fn put(&mut self, form: Form, at: Vec3, turn: f32, paint: Color) -> &mut Part {
        let id = self.parts.len() as u32;
        let part = Part::new(form, self.place(at), turn * self.flip, paint, (self.tag, id));
        self.parts.push(part);
        self.parts.last_mut().expect("one was put")
    }

    /// A block from one corner to the other.
    pub fn block(&mut self, x: Span, y: Span, z: Span, paint: Color) -> &mut Part {
        let size = vec3(x.1 - x.0, y.1 - y.0, z.1 - z.0);
        let middle = vec3(x.0 + x.1, y.0 + y.1, z.0 + z.1) * 0.5;
        self.put(Form::Block { size }, middle, 0.0, paint)
    }

    /// A block only to look at.
    pub fn seen(&mut self, x: Span, y: Span, z: Span, paint: Color) -> &mut Part {
        let part = self.block(x, y, z, paint);
        part.hard = false;
        part
    }

    /// A block by the middle of its foot, turned.
    pub fn turned(&mut self, foot: Vec3, size: Vec3, turn: f32, paint: Color) -> &mut Part {
        self.put(Form::Block { size }, foot + vec3(0.0, 0.0, size.z / 2.0), turn, paint)
    }

    /// A solid of the assets by its foot, only to look at.
    pub fn solid(&mut self, name: &'static str, foot: Vec3, turn: f32, scale: f32) -> &mut Part {
        let part = self.put(Form::Solid { name }, foot, turn, crate::town::paint::STONE);
        (part.scale, part.hard) = (scale, false);
        part
    }

    /// A wall with holes in it, none of which is over another: along x where `y` is thin, and
    /// else along y.
    pub fn wall(&mut self, x: Span, y: Span, z: Span, holes: &[Hole], paint: Color) {
        let along_x = x.1 - x.0 > y.1 - y.0;
        let long = if along_x { x } else { y };
        let mut piece = |s: Span, z: Span| {
            if s.1 - s.0 > 0.01 && z.1 - z.0 > 0.01 {
                if along_x { self.block(s, y, z, paint) } else { self.block(x, s, z, paint) };
            }
        };
        let mut from = long.0;
        for &(s, (low, high)) in holes {
            piece((from, s.0), z);
            piece(s, (z.0, low));
            piece(s, (high, z.1));
            from = s.1;
        }
        piece((from, long.1), z);
    }
}
