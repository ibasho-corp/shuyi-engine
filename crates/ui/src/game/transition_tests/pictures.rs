//! The screens' painted pictures through a look (ADR-0078 §3): the frame
//! shows the old ones, and the table ends as it would with no look; and a
//! window that uploads a picture only when its revision moved always shows
//! the frame's.

use proptest::prelude::*;

use super::*;
use crate::frame::painted::{Painted, PaintedId, PaintedSprite, PaintedTable};
use crate::frame::transition::Edge;
use crate::frame::{Item, PxRect};
use crate::settings::Motion;

const IDS: [PaintedId; 2] = [PaintedId::new("map"), PaintedId::new("hud")];

/// What a skin does to picture `IDS[.0]` as it draws a frame.
#[derive(Debug, Clone)]
enum Op {
    /// Writes its pixels, if it is there.
    Write(usize, u8),
    /// Takes it out.
    Remove(usize),
    /// Puts one of a width and a byte in.
    Insert(usize, u16, u8),
    /// Puts one in if none is there.
    GetOrInsert(usize, u8),
    /// Asks for one by its tag.
    Tagged(usize, u8),
}

fn of(width: u16, byte: u8) -> Painted {
    let mut picture = Painted::rgba(width, 1);
    picture.pixels_mut().fill(byte);
    picture
}

fn apply(table: &mut PaintedTable, op: &Op) {
    match *op {
        Op::Write(id, byte) => {
            if let Some(picture) = table.get_mut(IDS[id]) {
                picture.pixels_mut().fill(byte);
            }
        }
        Op::Remove(id) => _ = table.remove(IDS[id]),
        Op::Insert(id, width, byte) => _ = table.insert(IDS[id], of(width, byte)),
        Op::GetOrInsert(id, byte) => _ = table.get_or_insert_with(IDS[id], || of(2, byte)),
        Op::Tagged(id, byte) => {
            table.tagged_or_insert_with(IDS[id], &[byte], || of(2, byte));
        }
    }
}

/// What one frame does, and which pictures it shows an item of.
type Step = (Vec<Op>, [bool; 2]);

/// A screen, or a module over the screens, that does the steps of a list,
/// one a drawing.
struct Painter(Vec<Step>, RefCell<usize>);

impl Painter {
    fn new(steps: &[Step]) -> Self {
        Self(steps.to_vec(), RefCell::new(0))
    }

    fn paint(&self, buf: &mut GlyphBuffer) {
        let n = self.1.replace_with(|n| *n + 1);
        let Some((ops, shows)) = self.0.get(n) else {
            return;
        };
        for op in ops {
            apply(buf.pictures_mut(), op);
        }
        for (i, id) in IDS.into_iter().enumerate().filter(|&(i, _)| shows[i]) {
            let Some((w, h)) = buf.pictures().get(id).map(Painted::size) else {
                continue;
            };
            let x = i32::try_from(i).unwrap() * 32;
            let src = PxRect::new(0, 0, w.into(), h.into());
            let dest = PxRect::new(x, 0, 16, 16);
            buf.add_painted(PaintedSprite::new(id, src, dest, Layer::Over));
        }
    }
}

impl Screen<Toy> for Painter {
    fn name(&self) -> &'static str {
        "painter"
    }
    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }
    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        fill(buf, 'p');
        self.paint(buf);
    }
}

impl Module<Toy> for Painter {
    fn name(&self) -> &'static str {
        "painter"
    }
    fn install(&mut self, install: &mut Install<'_, Toy>) {
        install.hook(Hook::DrawOver);
    }
    fn draw_over(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        self.paint(buf);
    }
}

/// A window's textures: a picture is uploaded again when its revision or
/// its size moved, and dropped once a frame doesn't draw it.
#[derive(Default)]
struct Window(Vec<(PaintedId, Painted)>);

impl Window {
    /// Draws `frame`; fails if a texture shows other pixels than its
    /// picture.
    fn draw(&mut self, frame: &GlyphBuffer) {
        let shown = |id| {
            let of = |item: &Item| matches!(item, Item::Painted(p) if p.picture == id);
            frame.items().iter().any(of)
        };
        let next: Vec<_> = frame
            .pictures()
            .iter()
            .filter(|&(id, _)| shown(id))
            .collect();
        for &(id, picture) in &next {
            let key = |p: &Painted| (p.revision(), p.size());
            let held = self.0.iter().find(|(held, _)| *held == id);
            if let Some((_, held)) = held.filter(|(_, held)| key(held) == key(picture)) {
                assert_eq!(held.pixels(), picture.pixels(), "{id} {picture:?}");
            }
        }
        self.0 = next.into_iter().map(|(id, p)| (id, p.clone())).collect();
    }
}

/// A picture's id, size, pixels and tag: all but its revision.
type Looks = (PaintedId, (u16, u16), Vec<u8>, Vec<u8>);

/// The pictures of a frame, all but their revisions.
fn pictures(game: &Game<Toy>) -> Vec<Looks> {
    let all = game.buffer().pictures().iter();
    all.map(|(id, p)| (id, p.size(), p.pixels().to_vec(), p.tag().to_vec()))
        .collect()
}

/// The frames of a game doing `steps`, and its module `over`, 40 ms a
/// frame, asking for each look at its frame: the game after the last.
fn played(
    idle: IdleMotion,
    motion: Motion,
    steps: &[Step],
    over: &[Step],
    looks: &[(usize, TransitionLook)],
) -> Game<Toy> {
    let mut ctx = ctx();
    ctx.idle_motion = idle;
    ctx.change_settings(|s| s.motion = motion).unwrap();
    let mut game = Game::new(ctx, Box::new(Painter::new(steps)), GameHooks::default());
    if !over.is_empty() {
        game = game.with_module(Painter::new(over)).unwrap();
    }
    let mut window = Window::default();
    window.draw(game.buffer());
    for n in 0..steps.len().max(1) {
        for (_, look) in looks.iter().filter(|(at, _)| *at == n) {
            game.ctx_mut().transition_look(*look);
        }
        game.frame(&[], 0.04);
        window.draw(game.buffer());
    }
    // Any look still playing ends.
    game.frame(&[], 1.0);
    game.frame(&[], 1.0);
    window.draw(game.buffer());
    assert_eq!(game.transition(), None);
    game
}

fn op() -> impl Strategy<Value = Op> {
    let (id, byte) = (0..2_usize, 0..4_u8);
    prop_oneof![
        3 => (id.clone(), byte.clone()).prop_map(|(i, b)| Op::Write(i, b)),
        1 => id.clone().prop_map(Op::Remove),
        1 => (id.clone(), 1..3_u16, byte.clone()).prop_map(|(i, w, b)| Op::Insert(i, w, b)),
        2 => (id.clone(), byte.clone()).prop_map(|(i, b)| Op::GetOrInsert(i, b)),
        2 => (id, byte).prop_map(|(i, b)| Op::Tagged(i, b)),
    ]
}

fn steps(ops: usize) -> impl Strategy<Value = Vec<Step>> {
    let step = (proptest::collection::vec(op(), 0..ops), any::<[bool; 2]>());
    proptest::collection::vec(step, 8..20)
}

fn look() -> impl Strategy<Value = TransitionLook> {
    let ms = 80..500_u16;
    let red = Rgb::new(255, 0, 0);
    prop_oneof![
        3 => ms.clone().prop_map(move |ms| TransitionLook::fade(ms, red)),
        1 => ms.clone().prop_map(|ms| TransitionLook::wipe(ms, Edge::Right)),
        1 => ms.clone().prop_map(TransitionLook::dissolve),
        1 => ms.prop_map(move |ms| TransitionLook::dissolve(ms).through(red)),
        1 => Just(TransitionLook::Cut),
    ]
}

fn motion() -> impl Strategy<Value = Motion> {
    prop_oneof![Just(Motion::Full), Just(Motion::Reduced)]
}

proptest! {
    /// Any looks, over any change of the pictures: once they are over, the
    /// pictures are those of a game that plays none.
    #[test]
    fn after_any_look_the_pictures_are_those_of_no_look(
        steps in steps(3),
        looks in proptest::collection::vec((0..12_usize, look()), 1..3),
        motion in motion(),
    ) {
        let with = played(IdleMotion::On, motion, &steps, &[], &looks);
        let without = played(IdleMotion::Off, motion, &steps, &[], &looks);
        prop_assert_eq!(pictures(&with), pictures(&without));
    }

    /// With a module painting over the looks too, no revision ever names
    /// two pictures ([`Window::draw`] checks it).
    #[test]
    fn a_window_never_shows_a_pictures_old_pixels(
        steps in steps(3),
        over in steps(2),
        looks in proptest::collection::vec((0..12_usize, look()), 0..3),
        motion in motion(),
    ) {
        played(IdleMotion::On, motion, &steps, &over, &looks);
    }
}

/// Picture `IDS[0]`'s first byte in the frame.
fn map(game: &Game<Toy>) -> Option<u8> {
    game.buffer().pictures().get(IDS[0]).map(|p| p.pixels()[0])
}

#[test]
fn a_fade_shows_the_old_picture_then_the_new_one_written_once() {
    let mut steps: Vec<Step> = vec![(vec![Op::GetOrInsert(0, 1)], [true, false]); 2];
    steps.push((vec![Op::Write(0, 2)], [true, false]));
    steps.extend(vec![(vec![], [true, false]); 20]);
    let mut ctx = ctx();
    ctx.idle_motion = IdleMotion::On;
    let mut game = Game::new(ctx, Box::new(Painter::new(&steps)), GameHooks::default());
    game.ctx_mut().transition_look(FADE);
    game.frame(&[], 0.0);
    let mut seen = Vec::new();
    while let Some((_, permille)) = game.transition() {
        assert_eq!(map(&game), Some(if permille < 500 { 1 } else { 2 }));
        seen.push(permille);
        game.frame(&[], 0.04);
    }
    assert!(seen.iter().filter(|&&p| p < 500).count() > 3, "{seen:?}");
    assert_eq!(map(&game), Some(2));
}

#[test]
fn a_look_cut_short_gives_the_pictures_back() {
    let mut steps: Vec<Step> = vec![(vec![Op::GetOrInsert(0, 1)], [true, false])];
    steps.push((vec![Op::Write(0, 2)], [true, false]));
    steps.extend(vec![(vec![], [true, false]); 4]);
    let mut ctx = ctx();
    ctx.idle_motion = IdleMotion::On;
    let mut game = Game::new(ctx, Box::new(Painter::new(&steps)), GameHooks::default());
    game.ctx_mut().transition_look(FADE);
    game.frame(&[], 0.0);
    assert_eq!(map(&game), Some(1));
    game.ctx_mut().transition_look(TransitionLook::Cut);
    game.frame(&[], 0.0);
    assert_eq!((game.transition(), map(&game)), (None, Some(2)));
}

/// A screen whose backdrop's scene shows a picture of its byte, asked for
/// by its tag.
struct Scenic(Rc<RefCell<u8>>);

impl Screen<Toy> for Scenic {
    fn name(&self) -> &'static str {
        "scenic"
    }
    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }
    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let blank = Cell::new(' ', Rgb::new(9, 9, 9), Rgb::new(9, 9, 9));
        let mut scene = GlyphBuffer::new(4, 2, blank);
        scene.pictures_mut().insert(IDS[0], of(2, *self.0.borrow()));
        let whole = PxRect::new(0, 0, 2, 1);
        let item = PaintedSprite::new(IDS[0], whole, PxRect::new(0, 0, 16, 16), Layer::Over);
        scene.add_painted(item);
        fill(buf, 's');
        buf.set_backdrop(Rc::new(scene), buf.bounds(), (0.0, 0.0), 1);
    }
}

#[test]
fn a_fade_shows_the_pictures_of_the_old_frames_backdrop() {
    let byte = Rc::new(RefCell::new(1));
    let mut ctx = ctx();
    ctx.idle_motion = IdleMotion::On;
    let screen = Scenic(Rc::clone(&byte));
    let mut game = Game::new(ctx, Box::new(screen), GameHooks::default());
    byte.replace(2);
    game.ctx_mut().transition_look(FADE);
    for _ in 0..3 {
        game.frame(&[], 0.04);
        assert_eq!(map(&game), Some(1));
    }
    game.frame(&[], 1.0);
    assert_eq!(map(&game), Some(2));
}
