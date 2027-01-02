//! A screen of three menus a layout places, moved between by the
//! directions and the pointer through a [`Focus`]: a list, a wrapping menu
//! beside it, and a footer under both.

use shuyi_platform::harness::Harness;
use shuyi_ui::audio::MenuSound;
use shuyi_ui::focus::{Focus, FocusMap, FocusNode};
use shuyi_ui::frame::{GlyphBuffer, WidgetKey};
use shuyi_ui::input::{ActionSet, FrameInput, UiAction};
use shuyi_ui::layout::{Layout, Node, NodeKey, Style, layout_widgets};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{
    Handled, Menu, MenuItem, MenuView, PaintCtx, Size, Widget, WidgetEvent, WidgetInput,
};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

const LIST: NodeKey = NodeKey(1);
const TOOLS: NodeKey = NodeKey(2);
const FOOTER: NodeKey = NodeKey(3);

/// The three menus, where they go, the one with the focus, and what was
/// chosen, by its menu and item.
struct Page {
    menus: [(NodeKey, Menu); 3],
    places: Layout,
    focus: Focus,
    chosen: Vec<(NodeKey, u32)>,
}

fn menu(key: NodeKey, items: &[&str]) -> Menu {
    let items = items.iter().map(|&label| MenuItem::new(label));
    Menu::new(items.collect()).keyed(WidgetKey(key.0))
}

impl Page {
    fn new(ctx: &ToyCtx) -> Self {
        let menus = [
            (
                LIST,
                menu(LIST, &["Turnip", "Melon", "Fern"]).without_wrap(),
            ),
            (TOOLS, menu(TOOLS, &["Hoe", "Can"])),
            (FOOTER, menu(FOOTER, &["Leave"]).without_wrap()),
        ];
        let beside = Node::new(
            Style::row().with_gap(2),
            vec![Node::widget(LIST), Node::widget(TOOLS)],
        );
        let tree = Node::new(Style::column(), vec![beside, Node::widget(FOOTER)]);
        let widgets: Vec<(NodeKey, &dyn Widget<Toy>)> =
            menus.iter().map(|(key, menu)| (*key, menu as _)).collect();
        let places = layout_widgets(ctx, &tree, Size { w: 40, h: 12 }, &widgets);
        let nodes = widgets
            .iter()
            .map(|(key, widget)| FocusNode::new(*key).keeps(widget.keeps()));
        let map = FocusMap::new(&places, nodes.collect()).unwrap_or_else(|e| panic!("{e}"));
        Self {
            menus,
            places,
            focus: Focus::new(map),
            chosen: vec![],
        }
    }

    fn views(&self) -> Vec<MenuView> {
        let view = |(key, menu): &(NodeKey, Menu)| {
            let mut view = menu.view();
            view.active = self.focus.at() == Some(*key);
            view
        };
        self.menus.iter().map(view).collect()
    }
}

impl Screen<Toy> for Page {
    fn name(&self) -> &'static str {
        "page"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn widget_focus(&self) -> Option<&Focus> {
        Some(&self.focus)
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let pointer = input.pointer();
        self.focus.point(pointer, |widget| Some(NodeKey(widget.0)));
        for (key, menu) in &mut self.menus {
            let handled = Widget::handle(menu, ctx, &WidgetInput::new(None, pointer));
            if let Some(WidgetEvent::Chosen(item)) = handled.event() {
                self.chosen.push((*key, item));
            }
        }
        for &action in &input.actions {
            let at = self.focus.at();
            let Some((_, menu)) = self.menus.iter_mut().find(|(key, _)| Some(*key) == at) else {
                continue;
            };
            let handled = Widget::handle(menu, ctx, &WidgetInput::new(Some(action), None));
            if let (Handled::Unused, Some(dir)) = (handled, action.ui().and_then(UiAction::dir))
                && self.focus.pass(dir)
            {
                ctx.audio.menu(MenuSound::Move);
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        for (key, menu) in &self.menus {
            let paint = PaintCtx::new(ctx, self.places.rect(*key));
            menu.paint(&paint.with_focused(self.focus.at() == Some(*key)), buf);
        }
    }
}

fn page() -> Harness<Toy> {
    let ctx = toy::ctx();
    let page = Box::new(Page::new(&ctx));
    Harness::new(Game::new(ctx, page, GameHooks::default()))
}

fn screen(h: &Harness<Toy>) -> &Page {
    h.screen().unwrap_or_else(|| panic!("the page is open"))
}

/// Presses `key` and expects the focus at `at`, its menu alone active, on
/// its item `item`, and one move sound.
#[track_caller]
fn moves(h: &mut Harness<Toy>, key: &str, at: NodeKey, item: usize) {
    h.clear_audio().keys(key);
    assert_eq!(h.widget_focus(), Some(at), "{key}");
    assert_eq!(h.sounds(), ["ui_move"], "{key}");
    let page = screen(h);
    for ((key, menu), view) in page.menus.iter().zip(page.views()) {
        assert_eq!(view.active, *key == at, "{key:?}");
        if *key == at {
            assert_eq!(menu.focus(), item, "{key:?}");
        }
    }
}

#[test]
fn the_directions_move_between_the_menus_by_where_they_sit() {
    let mut h = page();
    assert_eq!(h.widget_focus(), Some(LIST));
    assert_eq!(h.unreachable_widgets(), []);
    moves(&mut h, "Right", TOOLS, 0);
    // The menu beside the list wraps: it keeps Down.
    moves(&mut h, "Down", TOOLS, 1);
    moves(&mut h, "Down", TOOLS, 0);
    moves(&mut h, "Left", LIST, 0);
    moves(&mut h, "Down", LIST, 1);
    moves(&mut h, "Down", LIST, 2);
    moves(&mut h, "Down", FOOTER, 0);
    moves(&mut h, "Up", LIST, 2);
    // Nowhere to go: no move and no sound.
    h.clear_audio().keys("Left");
    assert_eq!((h.widget_focus(), h.sounds()), (Some(LIST), vec![]));
}

#[test]
fn only_the_focused_menu_is_painted_with_a_bar() {
    let mut h = page();
    h.keys("Right");
    insta::assert_snapshot!(h.snapshot());
}

#[test]
fn the_pointer_takes_the_focus_to_the_menu_under_it() {
    let mut h = page();
    let can = h.game().buffer().hit_center(WidgetKey(TOOLS.0), 1);
    let (x, y) = can.unwrap_or_else(|| panic!("the can is shown"));
    h.point(x, y);
    assert_eq!(h.widget_focus(), Some(TOOLS));
    assert_eq!(screen(&h).menus[1].1.focus(), 1);
    // A pointer that stays still leaves it to the keys.
    h.keys("Left");
    assert_eq!(h.widget_focus(), Some(LIST));
    h.click_text("Leave");
    assert_eq!(h.widget_focus(), Some(FOOTER));
    assert_eq!(screen(&h).chosen, [(FOOTER, 0)]);
}

#[test]
fn a_screen_with_no_widget_focus_says_so() {
    let h = crate::toy();
    assert_eq!(h.widget_focus(), None);
    assert_eq!(h.unreachable_widgets(), []);
}
