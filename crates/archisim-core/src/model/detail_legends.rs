//! The numbered materials of a construction detail (W10, as ArchKit): a
//! number by each material cut, with its leader, and the legend that
//! names them. They belong to a view (a section, or a detail view made
//! from a zone of one) and are made on request from what it cuts; after
//! that they are the drawing's own: each number can be moved, its text
//! changed, and the marks' shape, size and the legend's place chosen.

use crate::{MaterialId, Model, ModelError, Point2};

/// How a number is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkShape {
    /// In a circle (the usual).
    #[default]
    Circle,
    /// In a square.
    Square,
    /// In a hexagon.
    Hexagon,
    /// The number alone, at the end of its leader.
    Plain,
}

impl MarkShape {
    pub const ALL: [MarkShape; 4] = [
        MarkShape::Circle,
        MarkShape::Square,
        MarkShape::Hexagon,
        MarkShape::Plain,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MarkShape::Circle => "Círculo",
            MarkShape::Square => "Cuadrado",
            MarkShape::Hexagon => "Hexágono",
            MarkShape::Plain => "Solo el número",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            MarkShape::Circle => "circle",
            MarkShape::Square => "square",
            MarkShape::Hexagon => "hexagon",
            MarkShape::Plain => "plain",
        }
    }

    pub fn from_key(k: &str) -> Self {
        match k {
            "square" => MarkShape::Square,
            "hexagon" => MarkShape::Hexagon,
            "plain" => MarkShape::Plain,
            _ => MarkShape::Circle,
        }
    }
}

/// Where the legend goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum LegendPlace {
    /// Beside the drawing (or the detail's frame), on the right.
    #[default]
    Right,
    Left,
    Above,
    Below,
    /// Where it was put: its top left corner, in the drawing's metres.
    At(Point2),
}

impl LegendPlace {
    /// The four places by the drawing, for a list to choose from.
    pub const SIDES: [LegendPlace; 4] = [
        LegendPlace::Right,
        LegendPlace::Left,
        LegendPlace::Above,
        LegendPlace::Below,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LegendPlace::Right => "A la derecha",
            LegendPlace::Left => "A la izquierda",
            LegendPlace::Above => "Arriba",
            LegendPlace::Below => "Abajo",
            LegendPlace::At(_) => "Donde la dejé",
        }
    }
}

/// One numbered material.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailMark {
    pub number: u32,
    pub material: MaterialId,
    /// What the legend says of it (the material's name to begin with).
    pub text: String,
    /// The point of the cut its leader starts from (drawing metres: along
    /// the section and height).
    pub anchor: Point2,
    /// Where its number is.
    pub label: Point2,
}

/// The numbers and the legend of a view.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailLegend {
    pub marks: Vec<DetailMark>,
    pub shape: MarkShape,
    /// The radius of the shape round a number, on paper (mm).
    pub size: f64,
    /// The height of the letters, on paper (mm).
    pub text_size: f64,
    pub place: LegendPlace,
    /// The legend's heading ("" for none).
    pub title: String,
}

impl Default for DetailLegend {
    fn default() -> Self {
        DetailLegend {
            marks: Vec::new(),
            shape: MarkShape::Circle,
            size: 2.0,
            text_size: 2.5,
            place: LegendPlace::Right,
            title: "Leyenda".into(),
        }
    }
}

impl DetailLegend {
    pub fn is_valid(&self) -> bool {
        let ok = |p: Point2| p.x.is_finite() && p.y.is_finite();
        self.size > 0.0
            && self.size.is_finite()
            && self.text_size > 0.0
            && self.text_size.is_finite()
            && self.marks.iter().all(|m| ok(m.anchor) && ok(m.label))
            && match self.place {
                LegendPlace::At(p) => ok(p),
                _ => true,
            }
    }
}

impl Model {
    /// The numbers and legend of a view (a section's or a detail view's
    /// id), if it has them.
    pub fn detail_legend(&self, view: u64) -> Option<&DetailLegend> {
        self.detail_legends
            .get(&view)
            .filter(|_| self.is_legend_view(view))
    }

    /// Every view's legend.
    pub fn detail_legends(&self) -> impl Iterator<Item = (u64, &DetailLegend)> + '_ {
        self.detail_legends
            .iter()
            .filter(|(id, _)| self.is_legend_view(**id))
            .map(|(id, l)| (*id, l))
    }

    fn is_legend_view(&self, id: u64) -> bool {
        self.section(crate::SectionId(id)).is_some()
            || self.draft_view(crate::DraftViewId(id)).is_some()
    }

    /// Gives a view its numbers and legend, or takes them away (`None`).
    pub fn set_detail_legend(
        &mut self,
        view: u64,
        legend: Option<DetailLegend>,
    ) -> Result<(), ModelError> {
        if !self.is_legend_view(view) {
            return Err(ModelError::UnknownElement(view));
        }
        match legend {
            None => {
                self.detail_legends.remove(&view);
            }
            Some(l) => {
                if !l.is_valid() {
                    return Err(ModelError::NonPositive("detail legend"));
                }
                if let Some(m) = l.marks.iter().find(|m| self.material(m.material).is_none()) {
                    return Err(ModelError::UnknownMaterial(m.material));
                }
                self.detail_legends.insert(view, l);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CutPattern, NewSection, SectionKind};

    #[test]
    fn a_section_keeps_its_legend() {
        let mut m = Model::new("p");
        let mat = m.add_material("Ladrillo", "brick", [180, 90, 60], CutPattern::Solid);
        let s = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Section,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(5.0, 0.0),
                depth: 5.0,
            })
            .unwrap();
        let legend = DetailLegend {
            marks: vec![DetailMark {
                number: 1,
                material: mat,
                text: "Ladrillo de medio pie".into(),
                anchor: Point2::new(1.0, 1.0),
                label: Point2::new(1.2, 1.3),
            }],
            shape: MarkShape::Hexagon,
            place: LegendPlace::At(Point2::new(3.0, 2.0)),
            ..Default::default()
        };
        m.set_detail_legend(s.0, Some(legend.clone())).unwrap();
        assert_eq!(m.detail_legend(s.0), Some(&legend));
        assert!(m.set_detail_legend(999_999, Some(legend.clone())).is_err());
        let bad = DetailLegend {
            size: 0.0,
            ..legend.clone()
        };
        assert!(m.set_detail_legend(s.0, Some(bad)).is_err());
        m.remove_section(s).unwrap();
        assert_eq!(m.detail_legends().count(), 0);
    }
}
