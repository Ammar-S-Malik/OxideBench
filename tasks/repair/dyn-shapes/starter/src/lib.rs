//! Shapes stored as trait objects.

use std::f64::consts::PI;
use std::thread::{self, JoinHandle};

/// A 2D shape.
pub trait Shape {
    fn area(&self) -> f64;

    fn name(&self) -> String;

    /// A copy of this shape with every length multiplied by `factor`.
    fn scaled<F: Into<f64>>(&self, factor: F) -> Box<dyn Shape>;

    /// The shape with all lengths equal to 1.
    fn unit() -> Self;

    /// `"<name> with area <area to 2 decimals>"`.
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub width: f64,
    pub height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }

    fn name(&self) -> String {
        "circle".to_owned()
    }

    fn scaled<F: Into<f64>>(&self, factor: F) -> Box<dyn Shape> {
        Box::new(Circle {
            radius: self.radius * factor.into(),
        })
    }

    fn unit() -> Self {
        Circle { radius: 1.0 }
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn name(&self) -> String {
        if (self.width - self.height).abs() < f64::EPSILON {
            "square".to_owned()
        } else {
            "rectangle".to_owned()
        }
    }

    fn scaled<F: Into<f64>>(&self, factor: F) -> Box<dyn Shape> {
        let f = factor.into();
        Box::new(Rect {
            width: self.width * f,
            height: self.height * f,
        })
    }

    fn unit() -> Self {
        Rect {
            width: 1.0,
            height: 1.0,
        }
    }
}

/// Sum of the areas.
#[must_use]
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// The shape with the largest area; the first one wins a tie.
#[must_use]
pub fn largest(shapes: &[Box<dyn Shape>]) -> Option<&dyn Shape> {
    let mut best: Option<&dyn Shape> = None;
    for s in shapes {
        if best.is_none_or(|b| s.area() > b.area()) {
            best = Some(s.as_ref());
        }
    }
    best
}

/// Every shape scaled by `factor`.
#[must_use]
pub fn scale_all(shapes: &[Box<dyn Shape>], factor: f64) -> Vec<Box<dyn Shape>> {
    shapes.iter().map(|s| s.scaled(factor)).collect()
}

/// Computes the total area on another thread.
#[must_use]
pub fn total_area_in_background(shapes: Vec<Box<dyn Shape>>) -> JoinHandle<f64> {
    thread::spawn(move || total_area(&shapes))
}
