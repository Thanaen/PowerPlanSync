//! Dessin des icônes de notification et de l'application, d'après
//! `design/aiguillage/icones/*.svg`. Les coordonnées sont celles des SVG, dans un carré de 100.

use crate::interface::theme::icon::*;

type Point = (f32, f32);

enum Shape {
    /// Carré arrondi, en retrait des bords.
    Plate { inset: f32, radius: f32 },
    /// Trait aux angles ronds.
    Stroke {
        points: &'static [Point],
        width: f32,
        round_ends: bool,
    },
}

pub struct Layer {
    color: u32,
    shape: Shape,
}

const fn plate(color: u32, inset: f32, radius: f32) -> Layer {
    Layer {
        color,
        shape: Shape::Plate { inset, radius },
    }
}

const fn line(color: u32, points: &'static [Point], width: f32) -> Layer {
    Layer {
        color,
        shape: Shape::Stroke {
            points,
            width,
            round_ends: true,
        },
    }
}

/// La boucle du « P » : ses bouts droits touchent la barre, ou s'interrompent net.
const fn open_loop(color: u32, points: &'static [Point], width: f32) -> Layer {
    Layer {
        color,
        shape: Shape::Stroke {
            points,
            width,
            round_ends: false,
        },
    }
}

const LOOP: &[Point] = &[
    (33., 24.),
    (56., 24.),
    (70., 38.),
    (70., 47.),
    (56., 61.),
    (33., 61.),
];
const INTERRUPTED: &[Point] = &[(33., 24.), (56., 24.), (70., 38.), (70., 50.)];
const BAR: &[Point] = &[(33., 18.), (33., 82.)];

/// Le liseré la détache d'une barre des tâches sombre.
pub const APPLIED: &[Layer] = &[
    plate(OUTLINE, 0., 24.),
    plate(NAVY, 6., 18.),
    open_loop(PINK, LOOP, 15.),
    line(WHITE, BAR, 14.),
];
pub const IDLE: &[Layer] = &[
    plate(SLATE, 0., 24.),
    line(WHITE, &[(50., 18.), (50., 82.)], 14.),
];
pub const SUSPENDED: &[Layer] = &[
    plate(AMBER, 0., 24.),
    open_loop(NAVY, INTERRUPTED, 15.),
    line(NAVY, BAR, 14.),
];
pub const ACTION_NEEDED: &[Layer] = &[
    plate(RED, 0., 24.),
    line(WHITE, &[(32., 32.), (68., 68.)], 13.),
    line(WHITE, &[(68., 32.), (32., 68.)], 13.),
];

/// Les pixels RGBA de l'icône, de `side` × `side`.
pub fn rgba(layers: &[Layer], side: u32) -> Vec<u8> {
    const SAMPLES: u32 = 8;
    let scale = 100. / (side * SAMPLES) as f32;
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let (mut sum, mut covered) = ([0; 3], 0);
            for sample in 0..SAMPLES * SAMPLES {
                let point = (
                    ((x * SAMPLES + sample % SAMPLES) as f32 + 0.5) * scale,
                    ((y * SAMPLES + sample / SAMPLES) as f32 + 0.5) * scale,
                );
                let top = layers.iter().rev().find(|l| contains(&l.shape, point));
                if let Some(layer) = top {
                    covered += 1;
                    for (sum, channel) in sum.iter_mut().zip(channels(layer.color)) {
                        *sum += u32::from(channel);
                    }
                }
            }
            rgba.extend(sum.map(|sum| (sum / covered.max(1)) as u8));
            rgba.push((255 * covered / (SAMPLES * SAMPLES)) as u8);
        }
    }
    rgba
}

fn channels(color: u32) -> [u8; 3] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8]
}

fn contains(shape: &Shape, point: Point) -> bool {
    match *shape {
        Shape::Plate { inset, radius } => {
            let edge = 50. - inset;
            let beyond = |v: f32| ((v - 50.).abs() - (edge - radius)).max(0.);
            (point.0 - 50.).abs() <= edge
                && (point.1 - 50.).abs() <= edge
                && beyond(point.0).hypot(beyond(point.1)) <= radius
        }
        Shape::Stroke {
            points,
            width,
            round_ends,
        } => {
            let near = |end: Point| (point.0 - end.0).hypot(point.1 - end.1) <= width / 2.;
            let joints = if round_ends {
                points
            } else {
                &points[1..points.len() - 1]
            };
            joints.iter().any(|joint| near(*joint))
                || points
                    .windows(2)
                    .any(|pair| beside_segment(point, pair[0], pair[1], width / 2.))
        }
    }
}

fn beside_segment(point: Point, start: Point, end: Point, reach: f32) -> bool {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let (px, py) = (point.0 - start.0, point.1 - start.1);
    let length = dx.hypot(dy);
    let along = (px * dx + py * dy) / length;
    (0. ..=length).contains(&along) && ((px * dy - py * dx) / length).abs() <= reach
}

#[cfg(test)]
mod tests {
    use image::codecs::ico::{IcoEncoder, IcoFrame};

    use super::*;

    const APPLICATION_BAR: &[Point] = &[(33., 17.), (33., 83.)];
    const APPLICATION: &[Layer] = &[
        plate(NAVY, 0., 23.),
        open_loop(PINK, LOOP, 11.),
        line(WHITE, APPLICATION_BAR, 11.),
    ];
    /// Traits plus épais, jusqu'à 24 px.
    const SMALL_APPLICATION: &[Layer] = &[
        plate(NAVY, 0., 23.),
        open_loop(PINK, LOOP, 15.),
        line(WHITE, APPLICATION_BAR, 15.),
    ];
    const ICO: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/icons/power-plan-sync.ico"
    );

    fn application_ico() -> Vec<u8> {
        let frames: Vec<_> = [16, 20, 24, 32, 40, 48, 64, 128, 256]
            .into_iter()
            .map(|side| {
                let layers = if side <= 24 {
                    SMALL_APPLICATION
                } else {
                    APPLICATION
                };
                let color = image::ExtendedColorType::Rgba8;
                IcoFrame::as_png(&rgba(layers, side), side, side, color).unwrap()
            })
            .collect();
        let mut ico = vec![];
        IcoEncoder::new(&mut ico).encode_images(&frames).unwrap();
        ico
    }

    /// Après un changement du dessin : `UPDATE_ICON=1 cargo test --lib application_icon`.
    #[test]
    fn the_application_icon_matches_its_drawing() {
        let drawn = application_ico();
        if std::env::var_os("UPDATE_ICON").is_some() {
            std::fs::write(ICO, &drawn).unwrap();
        }
        let (saved, drawn) = (images(&std::fs::read(ICO).unwrap()), images(&drawn));
        assert_eq!(saved.len(), 9);
        assert!(saved == drawn, "le .ico ne suit plus le dessin");
    }

    /// Toutes les images du fichier : `image` ne lit que la plus grande.
    fn images(ico: &[u8]) -> Vec<image::RgbaImage> {
        let number = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
        let count = usize::from(ico[4]);
        (0..count)
            .map(|entry| {
                let (size, start) = (number(6 + entry * 16 + 8), number(6 + entry * 16 + 12));
                let png = &ico[start..start + size];
                image::load_from_memory(png).unwrap().to_rgba8()
            })
            .collect()
    }

    #[test]
    fn each_state_keeps_its_own_shape_and_color() {
        let [applied, idle, suspended, action_needed] =
            [APPLIED, IDLE, SUSPENDED, ACTION_NEEDED].map(|layers| rgba(layers, 100));
        let at = |pixels: &[u8], x: u32, y: u32| {
            let start = ((y * 100 + x) * 4) as usize;
            let [r, g, b, a] = pixels[start..start + 4].try_into().unwrap();
            (u32::from_be_bytes([0, r, g, b]), a)
        };
        for pixels in [&applied, &idle, &suspended, &action_needed] {
            assert_eq!(at(pixels, 0, 0).1, 0);
        }
        // Le « P » entier, puis interrompu sous la courbe.
        assert_eq!(at(&applied, 50, 61), (PINK, 255));
        assert_eq!(at(&suspended, 70, 48), (NAVY, 255));
        assert_eq!(at(&suspended, 70, 52), (AMBER, 255));
        assert_eq!(at(&suspended, 50, 61), (AMBER, 255));
        assert_eq!(at(&applied, 2, 50), (OUTLINE, 255));
        assert_eq!(at(&applied, 10, 50), (NAVY, 255));
        // Une barre seule au centre, une croix.
        assert_eq!(at(&idle, 50, 50), (WHITE, 255));
        assert_eq!(at(&idle, 33, 50), (SLATE, 255));
        assert_eq!(at(&action_needed, 34, 34), (WHITE, 255));
        assert_eq!(at(&action_needed, 50, 30), (RED, 255));
    }
}
