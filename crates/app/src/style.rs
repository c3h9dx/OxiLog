//! Zaokrąglone rogi kontrolek. W iced 0.14 przyciski domyślnie mają promień 0, a pola,
//! listy rozwijane i pola wyboru 2 px; tu kolory zostają z motywu, zmienia się tylko promień.

use iced::widget::{button, checkbox, pick_list, text_input};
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

pub fn field(t: &Theme, s: text_input::Status) -> text_input::Style {
    let mut st = text_input::default(t, s);
    st.border.radius = RADIUS.into();
    st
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

/// Górne rogi paska tytułu podokna (dolne przykrywa zawartość).
pub fn title_radius() -> border::Radius {
    border::Radius::default().top_left(WINDOW_RADIUS).top_right(WINDOW_RADIUS)
}
