//! Garde visible ce que le clavier atteint : GPUI donne le focus sans faire défiler. L'élément
//! atteint porte [`reveal`] ; chaque zone qui défile, faite par [`scrolling`], le suit.

use gpui::{
    App, Bounds, Div, ElementId, Pixels, Point, ScrollHandle, Stateful, Window, canvas, div, point,
    prelude::*, px,
};

/// L'anneau de focus déborde de 3 px ; le reste évite de coller au bord.
const MARGIN: Pixels = px(8.);

/// Les positions sont arrondies aux pixels de l'écran.
const TOLERANCE: Pixels = px(1.);

/// À poser dans l'élément qui a le focus, ou dans l'option surlignée d'une liste, et seulement
/// tant qu'il l'a. Il demande à être vu quand il l'obtient ou change de place, pas quand
/// l'utilisateur fait défiler. L'élément doit avoir un identifiant.
pub fn reveal() -> impl IntoElement {
    let ask = canvas(
        |bounds, window, _| {
            let place = bounds.origin - window.element_offset();
            let moved = window.with_global_id("reveal".into(), |id, window| {
                window.with_element_state(id, |last: Option<Point<Pixels>>, _| {
                    (last != Some(place), place)
                })
            });
            // À la souris, l'élément est déjà sous le pointeur : le déplacer raterait le clic.
            if moved && window.last_input_was_keyboard() && !shown(bounds, window) {
                window.request_autoscroll(bounds.dilate(MARGIN));
            }
        },
        |_, _, _, _| {},
    );
    div()
        .debug_selector(|| "reveal".into())
        .absolute()
        .inset_0()
        .child(ask.size_full())
}

/// Une zone qui défile de haut en bas et montre l'élément atteint au clavier.
pub fn scrolling(id: impl Into<ElementId>, scroll: &ScrollHandle) -> Stateful<Div> {
    let id = id.into();
    div()
        .debug_selector(|| format!("scrolling-{id}"))
        .on_children_prepainted(follow(scroll))
        .id(id)
        .overflow_y_scroll()
        .track_scroll(scroll)
}

fn follow(scroll: &ScrollHandle) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
    let scroll = scroll.clone();
    move |_, window, _| {
        let Some(target) = window.take_autoscroll() else {
            return;
        };
        let view = scroll.bounds();
        let shift = shift(target, view);
        if shift != px(0.) {
            scroll.set_offset(scroll.offset() + point(px(0.), shift));
            window.request_animation_frame();
        }
        // Une zone dans une autre : la zone extérieure montre à son tour ce qui en dépasse.
        let target = (target + point(px(0.), shift)).intersect(&view);
        if !shown(target, window) {
            window.request_autoscroll(target);
        }
    }
}

fn shown(bounds: Bounds<Pixels>, window: &Window) -> bool {
    let mask = window.content_mask().bounds;
    bounds.top() >= mask.top() - TOLERANCE && bounds.bottom() <= mask.bottom() + TOLERANCE
}

/// Le plus petit déplacement qui montre `target` dans `view` ; son haut s'il n'y tient pas.
fn shift(target: Bounds<Pixels>, view: Bounds<Pixels>) -> Pixels {
    if target.top() < view.top() || target.size.height > view.size.height {
        view.top() - target.top()
    } else if target.bottom() > view.bottom() {
        view.bottom() - target.bottom()
    } else {
        px(0.)
    }
}

/// Presse `key` et vérifie que ce qui est atteint se voit en entier dans la zone `area` ; faux si
/// c'est ailleurs, par exemple dans la barre de titre.
#[cfg(test)]
pub fn press_and_see(key: &str, area: &'static str, cx: &mut gpui::VisualTestContext) -> bool {
    cx.simulate_keystrokes(key);
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let (Some(area), Some(reached)) = (cx.debug_bounds(area), cx.debug_bounds("reveal")) else {
        return false;
    };
    let inside = |y: Pixels| y >= area.top() - TOLERANCE && y <= area.bottom() + TOLERANCE;
    assert!(
        inside(reached.top()) && inside(reached.bottom()),
        "{key}: {reached:?} in {area:?}"
    );
    true
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    fn band(top: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(top)), size(px(100.), px(height)))
    }

    #[test]
    fn the_view_moves_no_more_than_needed() {
        let view = band(100., 200.);
        assert_eq!(shift(band(150., 40.), view), px(0.));
        assert_eq!(shift(band(80., 40.), view), px(20.));
        assert_eq!(shift(band(290., 40.), view), px(-30.));
    }

    #[test]
    fn a_target_taller_than_the_view_shows_its_top() {
        assert_eq!(shift(band(150., 400.), band(100., 200.)), px(-50.));
    }
}
