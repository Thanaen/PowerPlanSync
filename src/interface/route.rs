//! Le schéma du trajet, sous le statut de **Logiciels** (contrat, « Schéma du trajet ») : le plan de
//! retour est la voie principale, le plan d'un logiciel est une déviation. Les étapes viennent de
//! [`Route`] ; ici, seulement leur place et leur tracé. Le calcul des tracés se teste sans GPUI.

use gpui::{
    App, Bounds, Div, Hsla, PathBuilder, PathStyle, Pixels, Role, Stateful, StrokeOptions, Window,
    canvas, div, point, prelude::*, px, quad, size,
};

use crate::interface::motion;
use crate::interface::strings;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{REM, Theme, TypeStyled as _, rem, text};
use crate::interface::widgets;
use crate::presentation::{PlanTint, Route, RoutePlan, RouteStep, RouteTrack};

const STROKE: f32 = 10.;
const LARGE_RADIUS: f32 = 15.;
const SMALL_RADIUS: f32 = 10.;
/// Le trou d'une station, qui laisse voir la page.
const HOLE: f32 = 6.;
const CROSS_RADIUS: f32 = 11.;
/// La coupure entre deux plans qui se suivent.
const GAP: f32 = 4.;
const PLAN_PILL: gpui::Rems = rem(18.);

/// Les lignes d'une étiquette, à 100 % : « Maintenant », le logiciel, le plan.
const WHEN: f32 = 18.;
const LINE: f32 = 20.;
const PLAN_LINE: f32 = 19.;
const PLAN_GAP: f32 = 2.;

type Spot = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    /// Déjà parcouru. Sans teinte : le plan a disparu de Windows.
    Travelled(Option<PlanTint>),
    Upcoming(Option<PlanTint>),
    Untaken,
}

#[derive(Clone, Debug, PartialEq)]
struct Track {
    points: Vec<Spot>,
    paint: Paint,
    /// Bouts arrondis : une déviation qui rejoint la voie principale. Une coupure reste droite.
    round: (bool, bool),
}

#[derive(Clone, Debug, PartialEq)]
struct Station {
    at: Spot,
    /// La station où se trouve Windows.
    now: bool,
    paint: Paint,
}

#[derive(Clone, Debug, PartialEq)]
struct Label<'a> {
    step: &'a RouteStep,
    left: f32,
    top: f32,
    width: f32,
}

/// Tout ce que montre le schéma, en pixels depuis son coin haut gauche.
#[derive(Debug, Default, PartialEq)]
struct Drawing<'a> {
    height: f32,
    tracks: Vec<Track>,
    stations: Vec<Station>,
    cross: Option<Spot>,
    labels: Vec<Label<'a>>,
}

impl<'a> Drawing<'a> {
    fn track(&mut self, points: impl Into<Vec<Spot>>, paint: Paint, round: (bool, bool)) {
        self.tracks.push(Track {
            points: points.into(),
            paint,
            round,
        });
    }

    fn station(&mut self, at: Spot, now: bool, paint: Paint) {
        self.stations.push(Station { at, now, paint });
    }

    fn label(&mut self, step: &'a RouteStep, left: f32, top: f32, right: f32) {
        self.labels.push(Label {
            step,
            left,
            top,
            width: (right - left).max(0.),
        });
    }
}

fn tint(plan: Option<&RoutePlan>) -> Option<PlanTint> {
    plan?.mark.as_ref().map(|mark| mark.tint)
}

/// La hauteur de l'étiquette d'une étape. `scale` : la taille du texte de Windows.
fn label_height(step: &RouteStep, scale: f32) -> f32 {
    let mut height = WHEN;
    if !step.what.is_empty() {
        height += LINE;
    }
    if step.shows_plan {
        height += PLAN_GAP + PLAN_LINE;
    }
    height * scale
}

/// La voie va de gauche à droite. Sous 960 px, les stations se resserrent en proportion ; au-delà,
/// la voie se prolonge. `progress` : la part du trajet déjà faite par la station « Maintenant ».
fn horizontal<'a>(route: &'a Route, width: f32, scale: f32, progress: f32) -> Drawing<'a> {
    const REFERENCE: f32 = 960.;
    // Le seuil étroit suit la taille du texte : le tracé aussi, pour que les étiquettes tiennent.
    let ratio = (width / (REFERENCE * scale)).min(1.) * scale;
    let x = |place: f32| place * ratio;
    let rise = 94. * scale;
    let (branch, main) = (LARGE_RADIUS, LARGE_RADIUS + rise);
    let below = |station: Spot| station.1 + WHEN * scale;
    let above = |step: &RouteStep| main - LINE - label_height(step, scale);
    let descent = [(x(752.) - rise, branch), (x(752.), main)];
    let right = width - BASE_08.as_f32();

    let mut drawing = Drawing {
        height: main + LARGE_RADIUS,
        ..Drawing::default()
    };
    match route {
        Route::Cycle { now, next, back } => {
            let (current, returning) = (tint(now.plan.as_ref()), tint(back.plan.as_ref()));
            let ramp = [(x(119.), main), (x(119.) + rise, branch)];
            let station = (x(250.), branch);
            let home = (x(794.), main);
            drawing.track([ramp[0], descent[1]], Paint::Untaken, (false, false));
            drawing.track(
                [(0., main), ramp[0]],
                Paint::Travelled(returning),
                (false, false),
            );
            drawing.track(
                [descent[1], (width, main)],
                Paint::Upcoming(returning),
                (false, false),
            );
            if let Some(next) = next {
                let following = tint(next.plan.as_ref());
                let cut = x(440.);
                let stop = (x(470.), branch);
                drawing.track(
                    [station, (cut - GAP / 2., branch)],
                    Paint::Upcoming(current),
                    (false, false),
                );
                drawing.track(
                    [(cut + GAP / 2., branch), descent[0], descent[1]],
                    Paint::Upcoming(following),
                    (false, true),
                );
                drawing.station(stop, false, Paint::Travelled(following));
                let left = stop.0 - SMALL_RADIUS;
                drawing.label(
                    now,
                    station.0 - LARGE_RADIUS,
                    below(station),
                    left - BASE_12.as_f32(),
                );
                drawing.label(next, left, below(stop), descent[0].0 + BASE_06.as_f32());
            } else {
                drawing.track(
                    [station, descent[0], descent[1]],
                    Paint::Upcoming(current),
                    (false, true),
                );
                drawing.label(now, station.0 - LARGE_RADIUS, below(station), descent[0].0);
            }
            let path = [(x(40.), main), ramp[0], ramp[1], station];
            let (position, passed) = travel(&path, progress);
            if passed < path.len() - 1 {
                drawing.track(
                    [ramp[0], ramp[1], station],
                    Paint::Upcoming(current),
                    (true, false),
                );
            }
            if passed >= 1 {
                let mut points = path[1..=passed].to_vec();
                points.push(position);
                drawing.track(points, Paint::Travelled(current), (true, false));
            }
            drawing.station(position, true, Paint::Travelled(current));
            drawing.station(home, false, Paint::Travelled(returning));
            drawing.label(back, home.0 - SMALL_RADIUS, above(back), right);
        }
        Route::Suspended {
            before,
            now,
            back,
            main: home_plan,
        } => {
            let (reserved, chosen) = (tint(before.plan.as_ref()), tint(now.plan.as_ref()));
            let ramp = [(x(119.), main), (x(119.) + rise, branch)];
            let (was, station, home) = ((x(250.), branch), (x(470.), branch), (x(794.), main));
            let cut = x(440.);
            drawing.track([ramp[0], (width, main)], Paint::Untaken, (false, false));
            drawing.track(
                [(0., main), ramp[0]],
                Paint::Travelled(tint(Some(home_plan))),
                (false, false),
            );
            drawing.track(
                [ramp[0], ramp[1], (cut - GAP / 2., branch)],
                Paint::Travelled(reserved),
                (true, false),
            );
            drawing.track(
                [(cut + GAP / 2., branch), station],
                Paint::Travelled(chosen),
                (false, false),
            );
            drawing.station(was, false, Paint::Travelled(reserved));
            drawing.station(station, true, Paint::Travelled(chosen));
            drawing.station(home, false, Paint::Untaken);
            let left = station.0 - LARGE_RADIUS;
            drawing.label(
                before,
                was.0 - SMALL_RADIUS,
                below(was),
                left - BASE_12.as_f32(),
            );
            drawing.label(now, left, below(station), home.0 - SMALL_RADIUS);
            drawing.label(back, home.0 - SMALL_RADIUS, above(back), right);
        }
        Route::Refused {
            now,
            track: RouteTrack::Branch,
            main: home_plan,
            ..
        } => {
            let ramp = [(x(119.), main), (x(119.) + rise, branch)];
            let station = (x(250.), branch);
            let observed = tint(now.plan.as_ref());
            drawing.track([ramp[0], (width, main)], Paint::Untaken, (false, false));
            drawing.track(
                [station, descent[0], descent[1]],
                Paint::Untaken,
                (false, true),
            );
            drawing.track(
                [(0., main), ramp[0]],
                Paint::Travelled(tint(Some(home_plan))),
                (false, false),
            );
            drawing.track(
                [ramp[0], ramp[1], station],
                Paint::Travelled(observed),
                (true, false),
            );
            drawing.station(station, true, Paint::Travelled(observed));
            drawing.cross = Some((x(440.), branch));
            drawing.label(now, station.0 - LARGE_RADIUS, below(station), descent[0].0);
        }
        Route::Waiting { .. } | Route::Refused { .. } => {
            let off = OffBranch::of(route);
            let observed = tint(off.now.plan.as_ref());
            // La voie séparée prend la place de la déviation, qui se décale.
            let shift = if off.aside { 126. } else { 0. };
            let ramp = [(x(119. + shift), main), (x(119. + shift) + rise, branch)];
            let stop = (x(250. + shift), branch);
            drawing.track(
                [ramp[0], ramp[1], descent[0], descent[1]],
                Paint::Untaken,
                (false, false),
            );
            let station = (x(40.), if off.aside { branch } else { main });
            if off.aside {
                drawing.track([(0., main), (width, main)], Paint::Untaken, (false, false));
            } else {
                drawing.track(
                    [station, (width, main)],
                    Paint::Upcoming(observed),
                    (false, false),
                );
            }
            drawing.track(
                [(0., station.1), station],
                Paint::Travelled(observed),
                (false, false),
            );
            drawing.station(station, true, Paint::Travelled(observed));
            let top = if off.aside {
                below(station)
            } else {
                above(off.now)
            };
            drawing.label(
                off.now,
                station.0 - LARGE_RADIUS,
                top,
                ramp[0].0 + rise / 5.,
            );
            if let Some(next) = off.next {
                drawing.station(stop, false, Paint::Untaken);
                drawing.label(next, stop.0 - SMALL_RADIUS, below(stop), descent[0].0);
            }
            if off.closed {
                drawing.cross = Some((ramp[0].0 + rise / 2., main - rise / 2.));
            }
        }
    }
    drawing
}

/// En fenêtre étroite, la voie descend : la principale à gauche, la déviation à sa droite, puis les
/// étiquettes.
fn vertical<'a>(route: &'a Route, width: f32, scale: f32) -> Drawing<'a> {
    const MAIN: f32 = 30.;
    const BRANCH: f32 = 54.;
    const LABELS: f32 = 84.;
    const SHIFT: f32 = BRANCH - MAIN;
    /// Entre deux étiquettes.
    const BETWEEN: f32 = 17.;
    let right = width - BASE_16.as_f32();
    // Une station se place entre les deux premières lignes de son étiquette.
    let station =
        |step: &RouteStep, top: f32| top + (label_height(step, scale) / 2.).min(WHEN * scale);
    let mut drawing = Drawing::default();
    match route {
        Route::Cycle { now, .. }
        | Route::Suspended { before: now, .. }
        | Route::Refused {
            now,
            track: RouteTrack::Branch,
            ..
        } => {
            let first = tint(now.plan.as_ref());
            let ramp = [(MAIN, 14.), (BRANCH, 14. + SHIFT)];
            let top = 23.;
            let stop = (BRANCH, station(now, top));
            let bottom = top + label_height(now, scale);
            drawing.label(now, LABELS, top, right);
            match route {
                Route::Cycle { next, back, .. } => {
                    let returning = tint(back.plan.as_ref());
                    let mut leaving = (first, stop.1);
                    let mut turn = bottom + BASE_04.as_f32();
                    if let Some(next) = next {
                        let following = tint(next.plan.as_ref());
                        let top = bottom + BETWEEN;
                        let cut = top - 5.;
                        drawing.track(
                            [stop, (BRANCH, cut - GAP / 2.)],
                            Paint::Upcoming(first),
                            (false, false),
                        );
                        leaving = (following, cut + GAP / 2.);
                        turn = top + label_height(next, scale);
                        let second = (BRANCH, station(next, top));
                        drawing.station(second, false, Paint::Travelled(following));
                        drawing.label(next, LABELS, top, right);
                    }
                    let joined = (MAIN, turn + SHIFT);
                    let top = joined.1 + 2.;
                    let home = (MAIN, station(back, top));
                    drawing.height = top + label_height(back, scale) + 9.;
                    let under = [
                        Track {
                            points: vec![ramp[0], joined],
                            paint: Paint::Untaken,
                            round: (false, false),
                        },
                        Track {
                            points: vec![joined, (MAIN, drawing.height)],
                            paint: Paint::Upcoming(returning),
                            round: (false, false),
                        },
                    ];
                    drawing.tracks.splice(0..0, under);
                    drawing.track(
                        [(BRANCH, leaving.1), (BRANCH, turn), joined],
                        Paint::Upcoming(leaving.0),
                        (false, true),
                    );
                    drawing.track(
                        [(MAIN, 0.), ramp[0]],
                        Paint::Travelled(returning),
                        (false, false),
                    );
                    drawing.station(home, false, Paint::Travelled(returning));
                    drawing.label(back, LABELS, top, right);
                    drawing.track(
                        [ramp[0], ramp[1], stop],
                        Paint::Travelled(first),
                        (true, false),
                    );
                    drawing.station(stop, true, Paint::Travelled(first));
                }
                Route::Suspended {
                    now, back, main, ..
                } => {
                    let chosen = tint(now.plan.as_ref());
                    let top = bottom + BETWEEN;
                    let cut = top - 5.;
                    let current = (BRANCH, station(now, top));
                    let last = top + label_height(now, scale) + BETWEEN;
                    let home = (MAIN, station(back, last));
                    drawing.height = last + label_height(back, scale) + 9.;
                    drawing.track(
                        [ramp[0], (MAIN, drawing.height)],
                        Paint::Untaken,
                        (false, false),
                    );
                    drawing.track(
                        [(MAIN, 0.), ramp[0]],
                        Paint::Travelled(tint(Some(main))),
                        (false, false),
                    );
                    drawing.track(
                        [ramp[0], ramp[1], (BRANCH, cut - GAP / 2.)],
                        Paint::Travelled(first),
                        (true, false),
                    );
                    drawing.track(
                        [(BRANCH, cut + GAP / 2.), current],
                        Paint::Travelled(chosen),
                        (false, false),
                    );
                    drawing.station(stop, false, Paint::Travelled(first));
                    drawing.station(current, true, Paint::Travelled(chosen));
                    drawing.station(home, false, Paint::Untaken);
                    drawing.label(now, LABELS, top, right);
                    drawing.label(back, LABELS, last, right);
                }
                Route::Refused { main, .. } => {
                    let turn = bottom + BASE_24.as_f32();
                    let joined = (MAIN, turn + SHIFT);
                    drawing.height = joined.1 + 14.;
                    drawing.track(
                        [ramp[0], (MAIN, drawing.height)],
                        Paint::Untaken,
                        (false, false),
                    );
                    drawing.track(
                        [stop, (BRANCH, turn), joined],
                        Paint::Untaken,
                        (false, true),
                    );
                    drawing.track(
                        [(MAIN, 0.), ramp[0]],
                        Paint::Travelled(tint(Some(main))),
                        (false, false),
                    );
                    drawing.track(
                        [ramp[0], ramp[1], stop],
                        Paint::Travelled(first),
                        (true, false),
                    );
                    drawing.station(stop, true, Paint::Travelled(first));
                    drawing.cross = Some((BRANCH, bottom + BASE_08.as_f32()));
                }
                Route::Waiting { .. } => {}
            }
        }
        Route::Waiting { .. } | Route::Refused { .. } => {
            let off = OffBranch::of(route);
            let observed = tint(off.now.plan.as_ref());
            let current = (if off.aside { BRANCH } else { MAIN }, station(off.now, 0.));
            let leave = label_height(off.now, scale) + BASE_06.as_f32();
            let ramp = [(MAIN, leave), (BRANCH, leave + SHIFT)];
            let mut turn = ramp[1].1 + BASE_16.as_f32();
            if let Some(next) = off.next {
                let top = ramp[1].1 - 15.;
                turn = top + label_height(next, scale) + BASE_04.as_f32();
                drawing.station((BRANCH, station(next, top)), false, Paint::Untaken);
                drawing.label(next, LABELS, top, right);
            }
            let joined = (MAIN, turn + SHIFT);
            drawing.height = joined.1 + 14.;
            drawing.track(
                [ramp[0], ramp[1], (BRANCH, turn), joined],
                Paint::Untaken,
                (false, false),
            );
            let main = [(MAIN, 0.), (MAIN, drawing.height)];
            if off.aside {
                drawing.track(main, Paint::Untaken, (false, false));
            } else {
                drawing.track(
                    [current, main[1]],
                    Paint::Upcoming(observed),
                    (false, false),
                );
            }
            drawing.track(
                [(current.0, 0.), current],
                Paint::Travelled(observed),
                (false, false),
            );
            drawing.station(current, true, Paint::Travelled(observed));
            drawing.labels.insert(
                0,
                Label {
                    step: off.now,
                    left: LABELS,
                    top: 0.,
                    width: (right - LABELS).max(0.),
                },
            );
            if off.closed {
                drawing.cross = Some((MAIN + SHIFT / 2., leave + SHIFT / 2.));
            }
        }
    }
    drawing
}

/// Windows n'est pas sur la déviation : en attente, ou un refus l'en a tenu à l'écart.
struct OffBranch<'a> {
    now: &'a RouteStep,
    aside: bool,
    next: Option<&'a RouteStep>,
    /// Une croix ferme la déviation.
    closed: bool,
}

impl<'a> OffBranch<'a> {
    fn of(route: &'a Route) -> Self {
        match route {
            Route::Waiting {
                now, aside, next, ..
            } => Self {
                now,
                aside: *aside,
                next: next.as_ref(),
                closed: false,
            },
            Route::Refused { now, track, .. } => Self {
                now,
                aside: *track == RouteTrack::Aside,
                next: None,
                closed: true,
            },
            Route::Cycle { now, .. } | Route::Suspended { now, .. } => Self {
                now,
                aside: false,
                next: None,
                closed: false,
            },
        }
    }
}

/// Le point à `progress` du chemin, et l'index du dernier point dépassé.
fn travel(path: &[Spot], progress: f32) -> (Spot, usize) {
    let length = |a: Spot, b: Spot| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = path.windows(2).map(|leg| length(leg[0], leg[1])).sum();
    let mut left = total * progress.clamp(0., 1.);
    for (index, leg) in path.windows(2).enumerate() {
        let leg_length = length(leg[0], leg[1]);
        if left < leg_length {
            let part = left / leg_length;
            let along = |from: f32, to: f32| from + (to - from) * part;
            return (
                (along(leg[0].0, leg[1].0), along(leg[0].1, leg[1].1)),
                index,
            );
        }
        left -= leg_length;
    }
    (path[path.len() - 1], path.len() - 1)
}

fn color(paint: Paint, theme: &Theme) -> Hsla {
    // Un plan disparu n'a plus de couleur : le gris des contours reste lisible.
    let line = |tint: Option<PlanTint>| tint.map_or(theme.border, |tint| theme.plan(tint));
    match paint {
        Paint::Travelled(tint) => line(tint),
        Paint::Upcoming(tint) => theme.upcoming(line(tint)),
        Paint::Untaken => theme.untaken,
    }
}

/// Place les bords des traits sur des pixels de l'écran : un trait droit reste net à toute échelle.
struct PixelGrid {
    factor: f32,
    stroke: f32,
}

impl PixelGrid {
    fn new(window: &Window) -> Self {
        let factor = window.scale_factor();
        Self {
            factor,
            stroke: (STROKE * factor).round() / factor,
        }
    }

    fn center(&self, value: f32) -> f32 {
        let half = self.stroke / 2.;
        ((value - half) * self.factor).round() / self.factor + half
    }
}

fn stroke(points: &[Spot], width: f32, round: (bool, bool), color: Hsla, window: &mut Window) {
    use lyon_tessellation::{LineCap, LineJoin};
    let cap = |round| {
        if round { LineCap::Round } else { LineCap::Butt }
    };
    let options = StrokeOptions::default()
        .with_line_width(width)
        .with_line_join(LineJoin::Round)
        .with_start_cap(cap(round.0))
        .with_end_cap(cap(round.1));
    let mut path = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(options));
    for (index, (x, y)) in points.iter().enumerate() {
        let to = point(px(*x), px(*y));
        if index == 0 {
            path.move_to(to);
        } else {
            path.line_to(to);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn disc(center: Spot, radius: f32) -> Bounds<Pixels> {
    Bounds::new(
        point(px(center.0 - radius), px(center.1 - radius)),
        size(px(radius * 2.), px(radius * 2.)),
    )
}

struct Lines {
    tracks: Vec<Track>,
    stations: Vec<Station>,
    cross: Option<Spot>,
}

impl Lines {
    fn paint(self, bounds: Bounds<Pixels>, theme: &Theme, window: &mut Window) {
        let grid = PixelGrid::new(window);
        let place = |(x, y): Spot| {
            (
                grid.center(bounds.origin.x.as_f32() + x),
                grid.center(bounds.origin.y.as_f32() + y),
            )
        };
        for track in self.tracks {
            // Le bord de la page n'est pas un point du tracé : l'arrondir laisserait un jour.
            let points: Vec<Spot> = track.points.into_iter().map(place).collect();
            stroke(
                &points,
                grid.stroke,
                track.round,
                color(track.paint, theme),
                window,
            );
        }
        for station in self.stations {
            let radius = if station.now {
                LARGE_RADIUS
            } else {
                SMALL_RADIUS
            };
            let ring = match station.paint {
                Paint::Untaken => theme.border,
                paint => color(paint, theme),
            };
            window.paint_quad(quad(
                disc(place(station.at), radius),
                px(radius),
                theme.background,
                px(radius - HOLE),
                ring,
                gpui::BorderStyle::Solid,
            ));
        }
        if let Some(center) = self.cross {
            let (x, y) = place(center);
            let arm = 3.75;
            window.paint_quad(
                gpui::fill(disc((x, y), CROSS_RADIUS), theme.error).corner_radii(px(CROSS_RADIUS)),
            );
            for side in [-1., 1.] {
                stroke(
                    &[(x - arm, y - arm * side), (x + arm, y + arm * side)],
                    2.25,
                    (true, true),
                    theme.on_plan,
                    window,
                );
            }
        }
    }
}

fn label(label: Label, theme: &Theme) -> Div {
    let Label {
        step,
        left,
        top,
        width,
    } = label;
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .max_w(px(width))
        .flex()
        .flex_col()
        .child(
            div()
                .type_style(text::CAPTION)
                .text_color(theme.text_muted)
                .truncate()
                .child(step.when.clone()),
        )
        .when(!step.what.is_empty(), |label| {
            label.child(
                div()
                    .type_style(text::STRONG)
                    .text_color(theme.text)
                    .truncate()
                    .child(step.what.clone()),
            )
        })
        .when_some(
            step.plan.as_ref().filter(|_| step.shows_plan),
            |label, plan| {
                label.child(
                    div()
                        .pt(px(PLAN_GAP))
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(widgets::plan_pill(
                            plan.mark.as_ref(),
                            true,
                            PLAN_PILL,
                            theme,
                        ))
                        .child(
                            div()
                                .min_w_0()
                                .type_style(text::CONTROL)
                                .text_color(theme.text)
                                .truncate()
                                .child(strings::plan_label(&plan.name)),
                        ),
                )
            },
        )
}

/// Le schéma, sur toute la largeur de la page. `opening` : l'avancement linéaire de la déviation
/// qui s'ouvre, 1 au repos. Une seule image pour le Narrateur, hors de l'ordre de tabulation.
pub fn view(
    route: &Route,
    narrow: bool,
    opening: f32,
    theme: &Theme,
    window: &Window,
) -> Stateful<Div> {
    let width = window.viewport_size().width.as_f32();
    let scale = window.rem_size() / REM;
    let drawing = if narrow {
        vertical(route, width, scale)
    } else {
        horizontal(route, width, scale, motion::ease_in_out()(opening))
    };
    let lines = Lines {
        tracks: drawing.tracks,
        stations: drawing.stations,
        cross: drawing.cross,
    };
    let painted = theme.clone();
    div()
        .debug_selector(|| "route".into())
        .id("route")
        .role(Role::Image)
        .aria_label(route.accessible_name())
        .relative()
        .w_full()
        .h(px(drawing.height))
        .child(
            canvas(
                |_, _, _: &mut App| lines,
                move |bounds, lines, window, _| lines.paint(bounds, &painted, window),
            )
            .absolute()
            .size_full(),
        )
        .children(drawing.labels.into_iter().map(|each| label(each, theme)))
}

/// La voie et sa déviation vides, au-dessus de « Aucun jeu trouvé ».
pub fn emblem(theme: &Theme) -> impl IntoElement + use<> {
    let (main, branch) = (32., SMALL_RADIUS);
    let lines = move || {
        let mut drawing = Drawing::default();
        drawing.track([(0., main), (220., main)], Paint::Untaken, (false, false));
        drawing.track(
            [(59., main), (81., branch), (139., branch), (161., main)],
            Paint::Untaken,
            (false, false),
        );
        drawing.station((110., branch), false, Paint::Untaken);
        Lines {
            tracks: drawing.tracks,
            stations: drawing.stations,
            cross: None,
        }
    };
    // Les stations sont percées à la couleur du dialogue, pas de la page.
    let painted = Theme {
        background: theme.surface,
        ..theme.clone()
    };
    div().flex_none().w(px(220.)).h(px(38.)).child(
        canvas(
            move |_, _, _: &mut App| lines(),
            move |bounds, lines, window, _| lines.paint(bounds, &painted, window),
        )
        .size_full(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::PlanMark;

    fn plan(tint: PlanTint) -> RoutePlan {
        RoutePlan {
            name: "Plan".into(),
            mark: Some(PlanMark {
                tint,
                initials: "P".into(),
            }),
        }
    }

    fn step(what: &str, tint: PlanTint, shows_plan: bool) -> RouteStep {
        RouteStep {
            when: "Maintenant".into(),
            what: what.into(),
            plan: Some(plan(tint)),
            shows_plan,
        }
    }

    fn cycle(next: bool) -> Route {
        Route::Cycle {
            now: step("Battlefield 6", PlanTint::High, false),
            next: next.then(|| step("Blender", PlanTint::Ultimate, true)),
            back: step("", PlanTint::Normal, true),
        }
    }

    fn waiting(aside: bool) -> Route {
        Route::Waiting {
            now: step("Plan de retour", PlanTint::Normal, false),
            aside,
            next: Some(step("Plan du logiciel suivi", PlanTint::High, false)),
            main: plan(PlanTint::Normal),
        }
    }

    fn refused(track: RouteTrack) -> Route {
        Route::Refused {
            now: step("Plan de retour", PlanTint::Normal, false),
            track,
            refused: step("Battlefield 6", PlanTint::High, false),
            main: plan(PlanTint::Normal),
        }
    }

    fn routes() -> Vec<Route> {
        vec![
            cycle(true),
            cycle(false),
            waiting(false),
            waiting(true),
            Route::Suspended {
                before: step("Battlefield 6", PlanTint::High, true),
                now: step("Choisi dans Windows", PlanTint::Saver, false),
                back: RouteStep {
                    plan: None,
                    ..step("", PlanTint::Normal, false)
                },
                main: plan(PlanTint::Normal),
            },
            refused(RouteTrack::Main),
            refused(RouteTrack::Branch),
            refused(RouteTrack::Aside),
        ]
    }

    fn current(drawing: &Drawing) -> Spot {
        let stations: Vec<_> = drawing
            .stations
            .iter()
            .filter(|station| station.now)
            .collect();
        assert_eq!(stations.len(), 1, "Windows is at one station only");
        stations[0].at
    }

    #[test]
    fn every_line_is_straight_or_at_45_degrees_and_stays_in_its_box() {
        for route in routes() {
            let drawings = [(960., 1.), (840., 1.), (1920., 1.), (1920., 2.)]
                .map(|(width, scale)| (horizontal(&route, width, scale, 1.), width))
                .into_iter()
                .chain(
                    [(420., 1.), (420., 2.)]
                        .map(|(width, scale)| (vertical(&route, width, scale), width)),
                );
            for (drawing, width) in drawings {
                for leg in drawing
                    .tracks
                    .iter()
                    .flat_map(|track| track.points.windows(2))
                {
                    let (across, down) = ((leg[1].0 - leg[0].0).abs(), (leg[1].1 - leg[0].1).abs());
                    assert!(
                        across < 0.01 || down < 0.01 || (across - down).abs() < 0.01,
                        "{route:?} {leg:?}"
                    );
                }
                for station in &drawing.stations {
                    let radius = if station.now {
                        LARGE_RADIUS
                    } else {
                        SMALL_RADIUS
                    };
                    assert!(station.at.0 >= radius && station.at.0 + radius <= width);
                    assert!(
                        station.at.1 >= radius && station.at.1 + radius <= drawing.height,
                        "{route:?} {station:?} {}",
                        drawing.height
                    );
                }
                for label in &drawing.labels {
                    assert!(label.width > 0. && label.left + label.width <= width);
                }
            }
        }
    }

    #[test]
    fn wide_labels_never_share_the_same_place() {
        for route in routes() {
            for width in [840., 960., 1600.] {
                let drawing = horizontal(&route, width, 1., 1.);
                for (index, a) in drawing.labels.iter().enumerate() {
                    for b in &drawing.labels[index + 1..] {
                        assert!(
                            a.left + a.width <= b.left || b.left + b.width <= a.left,
                            "{a:?} {b:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn narrow_steps_read_from_top_to_bottom() {
        for route in routes() {
            let drawing = vertical(&route, 420., 1.);
            for pair in drawing.labels.windows(2) {
                assert!(pair[0].top + label_height(pair[0].step, 1.) <= pair[1].top);
            }
        }
    }

    #[test]
    fn only_a_refusal_closes_a_track() {
        for route in routes() {
            let refused = matches!(route, Route::Refused { .. });
            assert_eq!(horizontal(&route, 960., 1., 1.).cross.is_some(), refused);
            assert_eq!(vertical(&route, 420., 1.).cross.is_some(), refused);
        }
    }

    #[test]
    fn a_different_plan_leaves_the_main_track_and_a_plain_wait_stays_on_it() {
        let on_main = current(&horizontal(&waiting(false), 960., 1., 1.));
        let on_side = current(&horizontal(&waiting(true), 960., 1., 1.));
        assert!(on_side.1 < on_main.1);
        assert_eq!(on_side.0, on_main.0);
    }

    #[test]
    fn beyond_the_reference_width_the_track_extends_and_labels_stay() {
        let route = cycle(true);
        let (reference, wide) = (
            horizontal(&route, 960., 1., 1.),
            horizontal(&route, 1600., 1., 1.),
        );
        let lefts = |drawing: &Drawing| {
            drawing
                .labels
                .iter()
                .map(|label| label.left)
                .collect::<Vec<_>>()
        };
        assert_eq!(lefts(&reference), lefts(&wide));
        assert_eq!(reference.stations, wide.stations);
    }

    #[test]
    fn the_station_travels_from_the_wait_to_the_branch_and_nothing_else_moves() {
        let route = cycle(true);
        let [start, middle, end] =
            [0., 0.5, 1.].map(|progress| horizontal(&route, 960., 1., progress));
        let waiting = waiting(false);
        let waited = horizontal(&waiting, 960., 1., 1.);
        assert_eq!(
            current(&start),
            current(&waited),
            "the station does not jump"
        );
        assert!(current(&start).0 < current(&middle).0 && current(&middle).0 < current(&end).0);
        assert_eq!(start.labels, end.labels);
        assert_eq!(start.height, end.height);
        assert_eq!(start.stations[..1], end.stations[..1]);
    }
}
