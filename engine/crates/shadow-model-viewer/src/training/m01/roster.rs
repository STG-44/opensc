//! One field roster for the map and the personal supplies screen.
use super::{Squad, TacticalInput, View, campaign::SUPPLIES};
use crate::{
    localization::Language,
    training::{DIAGNOSTIC_PANEL_WIDTH, MapCamera},
    ui_controls::{ButtonVisualState, UiButton},
};
use bevy::{prelude::*, text::FontSize};
use shadow_model_viewer::campaign::ItemLocation;

const CARD: f32 = 184.;
const GAP: f32 = 6.;
const ARROW: f32 = 40.;
const ACTION: f32 = 112.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Component)]
pub(super) enum Command {
    Previous,
    Person(usize),
    Next,
    All,
    Promote,
    Supplies,
}

#[derive(Default)]
pub(super) struct Pages {
    first: usize,
    focus: Option<usize>,
}

#[derive(Clone, Copy)]
struct Layout {
    per_page: usize,
    first: usize,
    count: usize,
    card_width: f32,
    compact: bool,
}

impl Pages {
    fn layout(&mut self, width: f32, count: usize, focus: Option<usize>) -> Layout {
        let available = (width - DIAGNOSTIC_PANEL_WIDTH - 32.).max(1.);
        let compact = available < 2. * (CARD + GAP) + 3. * (ACTION + GAP);
        let space = available - if compact { 0. } else { 3. * (ACTION + GAP) };
        let paging = (CARD + GAP) * count as f32 > space;
        let room = if paging {
            space - 2. * (ARROW + GAP)
        } else {
            space
        };
        let per_page = ((room / (CARD + GAP)).floor() as usize).max(1);
        if self.focus != focus
            && let Some(i) = focus
        {
            self.first = i;
        }
        self.focus = focus;
        self.first = self.first.min(count.saturating_sub(1)) / per_page * per_page;
        let card_width = (room / per_page.min(count.max(1)) as f32 - GAP).clamp(1., 226.);
        Layout {
            per_page,
            first: self.first,
            count,
            card_width,
            compact,
        }
    }
}

impl Layout {
    fn visible(self, action: Command) -> bool {
        match action {
            Command::Previous | Command::Next => self.count > self.per_page,
            Command::Person(i) => {
                i < self.count && (self.first..self.first + self.per_page).contains(&i)
            }
            _ => !self.compact,
        }
    }
}

pub(super) fn supplies(squad: &Squad, i: usize, ru: bool) -> String {
    let member = &squad.members[i];
    let Some(session) = &squad.campaign else {
        return String::new();
    };
    let list = SUPPLIES
        .iter()
        .filter_map(|s| {
            let location = session.location(*s)?;
            if location.carrier()? != member.character? {
                return None;
            }
            let title = s.label(ru);
            Some(if matches!(location, ItemLocation::Worn(_)) {
                format!("{title} ({})", if ru { "надета" } else { "worn" })
            } else {
                title.to_owned()
            })
        })
        .collect::<Vec<_>>();
    if list.is_empty() {
        if ru {
            "Нет выданных предметов"
        } else {
            "No issued supplies"
        }
        .to_owned()
    } else {
        list.join(" · ")
    }
}

pub(super) fn apply(
    squad: &mut Squad,
    pages: &mut Pages,
    width: f32,
    command: Command,
    extend: bool,
) {
    let layout = pages.layout(width, squad.members.len(), squad.command_actor());
    if !layout.visible(command) {
        return;
    }
    match command {
        Command::Person(i) => {
            let add = extend && squad.view == View::Field;
            squad.select_where(|index, actor| index == i || (add && actor.selected));
        }
        Command::All if squad.view == View::Field => squad.select_where(|_, _| true),
        Command::Promote
            if squad.view == View::Field && squad.command_actor() != Some(squad.commander) =>
        {
            squad.promote()
        }
        Command::Supplies => {
            squad.view = if squad.view == View::Inventory {
                View::Field
            } else {
                View::Inventory
            }
        }
        Command::Next if layout.first + layout.per_page < layout.count => {
            pages.first += layout.per_page
        }
        Command::Previous => pages.first = pages.first.saturating_sub(layout.per_page),
        _ => {}
    }
}

#[derive(Component)]
pub(super) struct Strip;

#[derive(Component)]
pub(super) struct Label(Command);

pub(super) fn spawn(
    mut commands: Commands,
    camera: Single<Entity, With<MapCamera>>,
    squad: Res<Squad>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let face = fonts.add(Font::from_bytes(
        include_bytes!("../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf").to_vec(),
    ));
    let strip = commands
        .spawn((
            Strip,
            UiTargetCamera(*camera),
            GlobalZIndex(42),
            Node {
                position_type: PositionType::Absolute,
                left: px(DIAGNOSTIC_PANEL_WIDTH + 12.),
                right: px(12.),
                bottom: px(12.),
                justify_content: JustifyContent::Center,
                column_gap: px(GAP),
                display: Display::None,
                ..default()
            },
        ))
        .id();
    for command in std::iter::once(Command::Previous)
        .chain((0..squad.members.len()).map(Command::Person))
        .chain([
            Command::Next,
            Command::All,
            Command::Promote,
            Command::Supplies,
        ])
    {
        let width = match command {
            Command::Previous | Command::Next => ARROW,
            Command::Person(_) => CARD,
            _ => ACTION,
        };
        let card = matches!(command, Command::Person(_));
        let button = commands
            .spawn((
                ChildOf(strip),
                UiButton,
                command,
                Node {
                    width: px(width),
                    height: px(66),
                    border: UiRect::top(px(3)),
                    align_items: AlignItems::Center,
                    justify_content: if card {
                        JustifyContent::FlexStart
                    } else {
                        JustifyContent::Center
                    },
                    padding: UiRect::horizontal(px(if card { 12. } else { 4. })),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::BLACK),
                BorderColor::all(Color::NONE),
            ))
            .id();
        commands.spawn((
            ChildOf(button),
            Label(command),
            Text::default(),
            TextColor(Color::srgb(0.91, 0.94, 0.86)),
            TextFont {
                font: face.clone().into(),
                font_size: FontSize::Px(if card { 15. } else { 14. }),
                ..default()
            },
        ));
    }
}

fn caption(command: Command, squad: &Squad, ru: bool) -> String {
    let t = |a, b| if ru { a } else { b };
    match command {
        Command::Previous => "◀".into(),
        Command::Next => "▶".into(),
        Command::All => t("3   Все", "3   All").into(),
        Command::Promote => t("K  Командир", "K   Promote").into(),
        Command::Supplies if squad.view == View::Inventory => t("I   К карте", "I   Map").into(),
        Command::Supplies => t("I   Вещи", "I   Supplies").into(),
        Command::Person(i) => {
            let actor = &squad.members[i].actor;
            let name = &actor.display_name;
            let short = if name.chars().count() > 15 {
                format!("{}…", name.chars().take(14).collect::<String>())
            } else {
                name.clone()
            };
            let role = if squad.commander == i {
                t("Командир", "Commander")
            } else if squad.members[i].in_formation {
                t("В строю", "Following")
            } else {
                t("Отдельно", "Detached")
            };
            let posture = if ru {
                actor.posture.name()
            } else {
                ["Standing", "Crouched", "Prone"][actor.posture.index()]
            };
            format!("{:02}   {short}\n{role} · {posture}", i + 1)
        }
    }
}

pub(super) fn refresh(
    squad: Res<Squad>,
    mut input: ResMut<TacticalInput>,
    language: Res<Language>,
    window: Single<&Window>,
    mut strip: Single<&mut Node, (With<Strip>, Without<Command>)>,
    mut buttons: Query<(
        &Command,
        &ButtonVisualState,
        &mut Node,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut labels: Query<(&Label, &mut Text)>,
) {
    let inventory = squad.view == View::Inventory;
    let show = squad.view == View::Field || (inventory && window.height() >= 650.);
    let display = if show { Display::Flex } else { Display::None };
    if strip.display != display {
        strip.display = display;
    }
    if !show {
        return;
    }
    let focus = squad.command_actor();
    let layout = input
        .pages
        .layout(window.width(), squad.members.len(), focus);
    let can_promote = focus.is_some_and(|i| i != squad.commander)
        && squad.actors().filter(|a| a.selected).take(2).count() == 1;
    for (&command, state, mut node, mut background, mut border) in &mut buttons {
        let visible = layout.visible(command)
            && !(inventory && matches!(command, Command::Promote | Command::All));
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if !visible {
            continue;
        }
        let selected = if let Command::Person(i) = command {
            if node.width != px(layout.card_width) {
                node.width = px(layout.card_width);
            }
            if let Some(direct) = input.direct_actor() {
                direct == i
            } else if inventory {
                focus.unwrap_or(squad.commander) == i
            } else {
                squad.members[i].actor.selected
            }
        } else {
            false
        };
        let disabled = match command {
            Command::Previous => layout.first == 0,
            Command::Next => layout.first + layout.per_page >= layout.count,
            Command::Promote => !can_promote,
            _ => false,
        };
        let shade = if disabled {
            Color::srgba(0.07, 0.085, 0.08, 0.82)
        } else if *state != ButtonVisualState::None {
            Color::srgb(0.23, 0.38, 0.3)
        } else if selected {
            Color::srgb(0.14, 0.29, 0.24)
        } else {
            Color::srgba(0.04, 0.08, 0.07, 0.94)
        };
        let accent = if command == Command::Person(squad.commander) {
            Color::srgb(0.98, 0.72, 0.33)
        } else if selected {
            Color::srgb(0.54, 0.85, 0.65)
        } else {
            Color::srgb(0.21, 0.29, 0.24)
        };
        background.set_if_neq(BackgroundColor(shade));
        border.set_if_neq(BorderColor::all(accent));
    }
    for (label, mut text) in &mut labels {
        if layout.visible(label.0) {
            text.set_if_neq(Text::new(caption(
                label.0,
                &squad,
                *language == Language::Russian,
            )));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::tests::player;

    #[test]
    fn pages_cover_every_person_once_and_fit_the_field() {
        for width in [1024., 1280., 1920., 2520.] {
            for n in [2, 8, 12, 19, 70] {
                let mut pages = Pages::default();
                let mut group = Squad::new((0..n).map(|_| player()));
                group.select(1);
                let mut seen = Vec::new();
                loop {
                    let window = pages.layout(width, n, group.command_actor());
                    let people = (0..n)
                        .filter(|&i| window.visible(Command::Person(i)))
                        .collect::<Vec<_>>();
                    let mut used = (window.card_width + GAP) * people.len() as f32;
                    if window.visible(Command::Previous) {
                        used += 2. * (ARROW + GAP);
                    }
                    if !window.compact {
                        used += 3. * (ACTION + GAP);
                    }
                    assert!(used <= width - DIAGNOSTIC_PANEL_WIDTH - 31.);
                    assert!(!people.is_empty());
                    seen.extend(people);
                    apply(&mut group, &mut pages, width, Command::Next, false);
                    if pages.first == window.first {
                        break;
                    }
                }
                assert_eq!(seen, (0..n).collect::<Vec<_>>());
                apply(&mut group, &mut pages, width, Command::Person(n - 1), false);
                apply(&mut group, &mut pages, width, Command::Promote, false);
                if width >= 1280. {
                    assert_eq!(group.commander, n - 1);
                }
                group.select(1);
                let first = pages.layout(width, n, group.command_actor());
                assert!(first.visible(Command::Person(0)));
            }
        }
    }

    #[test]
    fn shared_roster_preserves_selection_and_uses_the_current_recipient() {
        use super::super::{
            campaign::{self, Session, Supply, arrival_party},
            mission::ARRIVAL_ACTIONS,
        };
        let mut group = Squad::new([player(), player()]);
        group
            .bind(Session::new(2).unwrap(), &arrival_party())
            .unwrap();
        let mut pages = Pages::default();
        let action =
            |group: &mut Squad, pages: &mut Pages, c, shift| apply(group, pages, 1280., c, shift);
        action(&mut group, &mut pages, Command::Person(0), false);
        action(&mut group, &mut pages, Command::Person(1), true);
        assert_eq!(group.mask(), 3);
        action(&mut group, &mut pages, Command::Person(1), false);
        action(&mut group, &mut pages, Command::Promote, false);
        assert_eq!(group.commander, 1);
        assert!(group.members[0].in_formation);
        action(&mut group, &mut pages, Command::All, false);
        assert_eq!(group.mask(), 3);
        for a in ARRIVAL_ACTIONS {
            campaign::interact(
                &mut group.mission,
                group.campaign.as_mut(),
                Some(arrival_party()[0]),
                a,
                None,
            );
        }
        action(&mut group, &mut pages, Command::Supplies, false);
        assert!(group.frozen());
        action(&mut group, &mut pages, Command::Person(0), true);
        assert_eq!(group.mask(), 1);
        group
            .campaign
            .as_mut()
            .unwrap()
            .issue_or_return(Supply::Jacket, arrival_party()[0])
            .unwrap();
        assert_eq!(supplies(&group, 0, true), "Рабочая куртка");
        assert_eq!(supplies(&group, 1, false), "No issued supplies");
        action(&mut group, &mut pages, Command::Supplies, false);
        assert!(!group.frozen());
        assert_eq!(group.commander, 1);
    }
}
