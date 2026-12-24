//! Zaokrąglone rogi kontrolek. W iced 0.14 przyciski domyślnie mają promień 0, a pola,
//! listy rozwijane i pola wyboru 2 px; tu kolory zostają z motywu, zmienia się tylko promień.

use iced::widget::{button, checkbox, container, pick_list, text_input};
use iced::{Theme, border};

/// Promień rogów przycisków, pól i list.
pub const RADIUS: f32 = 6.0;
/// Promień rogów podokien i okien dialogowych.
pub const WINDOW_RADIUS: f32 = 8.0;

/// Styl przycisku z motywu (`button::primary`, `button::secondary`…) z zaokrąglonymi rogami.
pub fn rounded(base: fn(&Theme, button::Status) -> button::Style) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |t, s| {
        let mut st = base(t, s);
        st.border.radius = RADIUS.into();
        st
    }
}

/// Wybrana pozycja listy: tło bez zmiany koloru tekstu w kolorze głównym.
pub fn selected_item(t: &Theme, s: button::Status) -> button::Style {
    let pair = t.extended_palette().primary.weak;
    button::Style { background: Some(pair.color.into()), text_color: pair.text, border: border::rounded(4), ..button::text(t, s) }
}

pub fn field(t: &Theme, s: text_input::Status) -> text_input::Style {
    let mut st = text_input::default(t, s);
    st.border.radius = RADIUS.into();
    st
}

/// Czerwona ramka błędnego pola, taka sama w każdym stanie (highlight-contest-entry-errors D5).
/// Rysowana wewnątrz pola, więc nie zmienia układu.
fn error_border(t: &Theme) -> iced::Border {
    iced::Border { color: t.extended_palette().danger.base.color, width: 2.0, radius: RADIUS.into() }
}

pub fn field_error(t: &Theme, s: text_input::Status) -> text_input::Style {
    text_input::Style { border: error_border(t), ..field(t, s) }
}

pub fn pick_error(t: &Theme, s: pick_list::Status) -> pick_list::Style {
    pick_list::Style { border: error_border(t), ..pick(t, s) }
}

pub fn pick(t: &Theme, s: pick_list::Status) -> pick_list::Style {
    let mut st = pick_list::default(t, s);
    st.border.radius = RADIUS.into();
    st
}

pub fn check(t: &Theme, s: checkbox::Status) -> checkbox::Style {
    let mut st = checkbox::primary(t, s);
    st.border.radius = 4.0.into();
    st
}

/// Tło treści okna, jednakowe w ramkach i osobnych oknach (unify-window-background D1).
pub fn window(t: &Theme) -> container::Style {
    let pair = t.extended_palette().background.weakest;
    container::Style { background: Some(pair.color.into()), text_color: Some(pair.text), ..Default::default() }
}

/// Tło okna z obramowaniem: podokna i okna dialogowe rysowane nad nimi.
pub fn frame(t: &Theme, radius: f32) -> container::Style {
    container::Style { border: iced::Border { radius: radius.into(), ..container::bordered_box(t).border }, ..window(t) }
}

/// Ramka rozwiniętego menu: pasek menu w oknie i menu podręczne Band Mapy.
pub fn menu(t: &Theme) -> container::Style {
    let mut st = container::bordered_box(t);
    st.border.radius = RADIUS.into();
    st.shadow = iced::Shadow { color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.25), offset: iced::Vector::new(0.0, 3.0), blur_radius: 10.0 };
    st
}

/// Górne rogi paska tytułu podokna (dolne przykrywa zawartość).
pub fn title_radius() -> border::Radius {
    border::Radius::default().top_left(WINDOW_RADIUS).top_right(WINDOW_RADIUS)
}

/// Ramka nowego mnożnika na Band Mapie (add-band-segments D9). W ciemnym wyglądzie jaśniejsza
/// niż zieleń motywu, która ginie na tle okna.
pub fn multiplier_frame(t: &iced::Theme) -> iced::Color {
    let p = t.extended_palette();
    if p.is_dark { iced::color!(0x2fbf8f) } else { p.success.base.color }
}

/// Szary znak duplikatu w Clusterze i na Band Mapie (add-contest-dupe-color D5), czytelny
/// także na tle zaznaczonego wiersza.
pub fn dupe_text(t: &iced::Theme) -> iced::Color {
    if t.extended_palette().is_dark { iced::color!(0xb4b4b4) } else { iced::color!(0x606060) }
}

/// Tło i kolor tekstu oznaczenia nowości (add-dxcc D7): czerwony (`danger`) albo
/// pomarańczowy (`warning`) z palety motywu, czytelne w jasnym i ciemnym motywie.
pub fn mark_colors(t: &iced::Theme, m: crate::dxcc_state::Mark) -> (iced::Color, iced::Color) {
    let p = t.extended_palette();
    let pair = match m {
        crate::dxcc_state::Mark::New => p.danger.base,
        crate::dxcc_state::Mark::Unconfirmed => p.warning.base,
    };
    (pair.color, pair.text)
}

/// Kolor tekstu oznaczenia w Clusterze, czytelny także na tle zaznaczonego wiersza.
pub fn spot_mark_text(theme: &Theme, mark: crate::dxcc_state::Mark) -> iced::Color {
    use crate::dxcc_state::Mark;

    match (theme.extended_palette().is_dark, mark) {
        (false, Mark::New) => iced::color!(0x8e1224),
        (false, Mark::Unconfirmed) => iced::color!(0x713900),
        (true, Mark::New) => iced::color!(0xffd0d4),
        (true, Mark::Unconfirmed) => iced::color!(0xffdcaa),
    }
}

/// Kolor ikonki stanu serwera w oknie Cluster (add-cluster-status-icons D2).
pub fn cluster_status(theme: &Theme, status: crate::cluster::ClusterStatus) -> iced::Color {
    use crate::cluster::ClusterStatus;

    match (theme.extended_palette().is_dark, status) {
        (false, ClusterStatus::Connected) => iced::color!(0x1a7f37),
        (false, ClusterStatus::Connecting) => iced::color!(0xb35900),
        (false, ClusterStatus::Disconnected) => iced::color!(0xc62828),
        (true, ClusterStatus::Connected) => iced::color!(0x3fbf6f),
        (true, ClusterStatus::Connecting) => iced::color!(0xffa040),
        (true, ClusterStatus::Disconnected) => iced::color!(0xff6b6b),
    }
}

/// Tło i tekst wiersza okna DX-pedition (add-dxpedition-window D6): zielone, gdy znak jest
/// w spotach, a w pozostałych wierszach kolor główny, gdy ekspedycja trwa.
pub fn expedition_row(theme: &Theme, active: bool, spotted: bool) -> Option<iced::theme::palette::Pair> {
    let palette = theme.extended_palette();
    if spotted {
        Some(palette.success.weak)
    } else {
        active.then_some(palette.primary.weak)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// highlight-contest-entry-errors 3.1: ramka błędu jest taka sama w każdym stanie pola.
    #[test]
    fn ramka_bledu() {
        for theme in [Theme::Light, Theme::Dark] {
            let red = theme.extended_palette().danger.base.color;
            for s in [text_input::Status::Active, text_input::Status::Hovered, text_input::Status::Focused { is_hovered: false }] {
                let border = field_error(&theme, s).border;
                assert_eq!((border.color, border.width), (red, 2.0));
                assert_ne!(field(&theme, s).border.color, red);
            }
            for s in [pick_list::Status::Active, pick_list::Status::Hovered, pick_list::Status::Opened { is_hovered: false }] {
                let border = pick_error(&theme, s).border;
                assert_eq!((border.color, border.width), (red, 2.0));
                assert_ne!(pick(&theme, s).border.color, red);
            }
        }
    }

    use crate::dxcc_state::Mark;

    fn luminance(c: iced::Color) -> f32 {
        let ch = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b)
    }

    fn contrast(a: iced::Color, b: iced::Color) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn tekst_oznaczen_clustera_na_tle_wiersza() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.extended_palette();
            let red = spot_mark_text(&theme, Mark::New);
            let orange = spot_mark_text(&theme, Mark::Unconfirmed);
            assert_ne!(red, orange);
            assert!(contrast(red, palette.success.weak.color) >= 4.5, "{theme}: znak DX na tle mnożnika");
            for background in [palette.background.base.color, palette.background.weakest.color, palette.background.weak.color, palette.primary.weak.color] {
                assert!(contrast(red, background) >= 4.5, "{theme}: czerwony tekst na {background:?}");
                assert!(contrast(orange, background) >= 4.5, "{theme}: pomarańczowy tekst na {background:?}");
            }
        }
    }

    /// add-contest-dupe-color 2.1: szary czytelny na tle okna i wierszy, inny niż zwykły tekst.
    #[test]
    fn szary_duplikat() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.extended_palette();
            let grey = dupe_text(&theme);
            for background in [palette.background.base.color, palette.background.weakest.color, palette.background.weak.color, palette.primary.weak.color] {
                assert!(contrast(grey, background) >= 3.0, "{theme}: {}", contrast(grey, background));
            }
            assert!(contrast(grey, palette.background.base.text) >= 1.6, "{theme}: {}", contrast(grey, palette.background.base.text));
        }
    }

    /// add-cluster-status-icons 1.1: ikonki stanu serwera widoczne na tle okna.
    #[test]
    fn ikonki_stanu_serwera_na_tle_okna() {
        use crate::cluster::ClusterStatus::{Connected, Connecting, Disconnected};
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.extended_palette();
            for status in [Connected, Connecting, Disconnected] {
                for background in [palette.background.base.color, palette.background.weakest.color] {
                    let contrast = contrast(cluster_status(&theme, status), background);
                    assert!(contrast >= 3.0, "{theme}, {status:?}: {contrast}");
                }
            }
        }
    }

    /// Oznaczenia okna DX-pedition: tło ze spotem, tło trwającej i zwykłe tło różne od siebie,
    /// a tekst na nich czytelny.
    #[test]
    fn oznaczenia_ekspedycji_na_tle_wiersza() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.extended_palette();
            assert!(expedition_row(&theme, false, false).is_none(), "{theme}: zwykły wiersz");
            let active = expedition_row(&theme, true, false).unwrap();
            let spotted = expedition_row(&theme, true, true).unwrap();
            assert_eq!(expedition_row(&theme, false, true), Some(spotted), "{theme}: nadchodząca ze spotem tak samo");
            assert!(active.color != spotted.color && ![active.color, spotted.color].contains(&palette.background.weakest.color), "{theme}");
            for row in [active, spotted] {
                assert!(contrast(row.text, row.color) >= 4.5, "{theme}: tekst na {:?}", row.color);
            }
        }
    }

    /// Oznaczenia nowości czytelne w jasnym i ciemnym motywie (add-dxcc D7): tekst na tle
    /// oznaczenia, oba stopnie różne od siebie i od tła okna, podpis Band Mapy na tle okna.
    #[test]
    fn kolory_oznaczen_w_obu_motywach() {
        for theme in [iced::Theme::Light, iced::Theme::Dark] {
            let background = theme.extended_palette().background;
            let (red, red_text) = mark_colors(&theme, Mark::New);
            let (orange, orange_text) = mark_colors(&theme, Mark::Unconfirmed);
            assert!(contrast(red, red_text) >= 3.0, "{theme}: tekst na czerwonym");
            assert!(contrast(orange, orange_text) >= 3.0, "{theme}: tekst na pomarańczowym");
            assert_ne!(red, orange, "{theme}");
            for window in [background.base.color, background.weakest.color] {
                assert!(contrast(red, window) >= 2.0, "{theme}: czerwony podpis na tle okna");
                assert!(contrast(orange, window) >= 1.5, "{theme}: pomarańczowy podpis na tle okna");
                assert!(contrast(multiplier_frame(&theme), window) >= 3.0, "{theme}: ramka mnożnika na tle okna");
            }
        }
    }
}
