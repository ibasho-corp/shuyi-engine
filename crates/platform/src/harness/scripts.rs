//! [`Scripts`]: the [`Harness`]'s scripts on a game's own wrapper of it.

use core::time::Duration;

#[cfg(feature = "std")]
use shuyi_assets::bundle::Layer;
use shuyi_assets::keymap::CrankDef;
use shuyi_core::WallTime;
use shuyi_ui::frame::WidgetKey;
use shuyi_ui::input::pad::PadKind;
use shuyi_ui::{GameData, RawInputEvent};

use super::Harness;
use crate::alloc_prelude::*;
use crate::dropped::DroppedFile;
use crate::platform::SystemEvent;
use crate::player_files::ChosenFile;

/// Every script of the [`Harness`], for a type that wraps one: a game that
/// gives its `Harness` lookups of its own implements this, and a chain
/// then keeps the wrapper's methods. Each script calls the `Harness`'s own
/// and returns the wrapper. The setters that say how a run is measured
/// (`keep_logs`, `set_clock` and the like) are not scripts: call them on
/// [`harness`](Scripts::harness).
///
/// ```
/// use shuyi_platform::harness::{Harness, Scripts};
/// use shuyi_ui::toy::{self, Toy};
///
/// struct Farm(Harness<Toy>);
///
/// impl Scripts for Farm {
///     type Game = Toy;
///     fn harness(&mut self) -> &mut Harness<Toy> {
///         &mut self.0
///     }
/// }
///
/// impl Farm {
///     fn on_menu(&mut self) -> bool {
///         self.0.top_screen() == "menu"
///     }
/// }
///
/// assert!(Farm(Harness::new(toy::game())).keys("f").on_menu());
/// ```
pub trait Scripts {
    /// The game's data, as the [`Harness`] has it.
    type Game: GameData;

    /// The wrapped `Harness`.
    fn harness(&mut self) -> &mut Harness<Self::Game>;

    /// [`Harness::music_load_delay`].
    fn music_load_delay(&mut self, seconds: f32) -> &mut Self {
        self.harness().music_load_delay(seconds);
        self
    }

    /// [`Harness::voice_length`].
    fn voice_length(&mut self, seconds: f32) -> &mut Self {
        self.harness().voice_length(seconds);
        self
    }

    /// [`Harness::set_voice_manifest`].
    fn set_voice_manifest(&mut self, manifest: Option<&str>) -> &mut Self {
        self.harness().set_voice_manifest(manifest);
        self
    }

    /// [`Harness::without_music`].
    fn without_music(&mut self) -> &mut Self {
        self.harness().without_music();
        self
    }

    /// [`Harness::use_pad`].
    fn use_pad(&mut self, kind: PadKind) -> &mut Self {
        self.harness().use_pad(kind);
        self
    }

    /// [`Harness::change_file`].
    #[cfg(feature = "std")]
    fn change_file(&mut self, layer: Layer, path: &str, bytes: Vec<u8>) -> &mut Self {
        self.harness().change_file(layer, path, bytes);
        self
    }

    /// [`Harness::watch_files`].
    fn watch_files(&mut self, on: bool) -> &mut Self {
        self.harness().watch_files(on);
        self
    }

    /// [`Harness::keys`].
    fn keys(&mut self, script: &str) -> &mut Self {
        self.harness().keys(script);
        self
    }

    /// [`Harness::type_text`].
    fn type_text(&mut self, text: &str) -> &mut Self {
        self.harness().type_text(text);
        self
    }

    /// [`Harness::down`].
    fn down(&mut self, chord: &str) -> &mut Self {
        self.harness().down(chord);
        self
    }

    /// [`Harness::up`].
    fn up(&mut self, chord: &str) -> &mut Self {
        self.harness().up(chord);
        self
    }

    /// [`Harness::hold`].
    fn hold(&mut self, chord: &str, seconds: f32) -> &mut Self {
        self.harness().hold(chord, seconds);
        self
    }

    /// [`Harness::pad`].
    fn pad(&mut self, script: &str) -> &mut Self {
        self.harness().pad(script);
        self
    }

    /// [`Harness::set_crank`].
    fn set_crank(&mut self, def: CrankDef) -> &mut Self {
        self.harness().set_crank(def);
        self
    }

    /// [`Harness::crank`].
    fn crank(&mut self, degrees: f32) -> &mut Self {
        self.harness().crank(degrees);
        self
    }

    /// [`Harness::act`].
    fn act(&mut self, action: <Self::Game as GameData>::Action) -> &mut Self {
        self.harness().act(action);
        self
    }

    /// [`Harness::show_debug`].
    fn show_debug(&mut self, channels: &str) -> &mut Self {
        self.harness().show_debug(channels);
        self
    }

    /// [`Harness::system`].
    fn system(&mut self, event: SystemEvent) -> &mut Self {
        self.harness().system(event);
        self
    }

    /// [`Harness::away`].
    fn away(&mut self, time: Duration) -> &mut Self {
        self.harness().away(time);
        self
    }

    /// [`Harness::resize`].
    fn resize(&mut self, width: u32, height: u32) -> &mut Self {
        self.harness().resize(width, height);
        self
    }

    /// [`Harness::drop_file`].
    fn drop_file(&mut self, name: &str, bytes: Vec<u8>) -> &mut Self {
        self.harness().drop_file(name, bytes);
        self
    }

    /// [`Harness::drop_files`].
    fn drop_files(&mut self, files: Vec<DroppedFile>) -> &mut Self {
        self.harness().drop_files(files);
        self
    }

    /// [`Harness::answer_next_ask`].
    fn answer_next_ask(&mut self, answer: ChosenFile) -> &mut Self {
        self.harness().answer_next_ask(answer);
        self
    }

    /// [`Harness::hold_pad`].
    fn hold_pad(&mut self, button: &str, seconds: f32) -> &mut Self {
        self.harness().hold_pad(button, seconds);
        self
    }

    /// [`Harness::wait`].
    fn wait(&mut self, seconds: f32) -> &mut Self {
        self.harness().wait(seconds);
        self
    }

    /// [`Harness::steps`].
    fn steps(&mut self, count: u32) -> &mut Self {
        self.harness().steps(count);
        self
    }

    /// [`Harness::frame`].
    fn frame(&mut self, events: &[RawInputEvent], dt: f32) -> &mut Self {
        self.harness().frame(events, dt);
        self
    }

    /// [`Harness::clear_audio`].
    fn clear_audio(&mut self) -> &mut Self {
        self.harness().clear_audio();
        self
    }

    /// [`Harness::set_wall_time`].
    fn set_wall_time(&mut self, now: WallTime) -> &mut Self {
        self.harness().set_wall_time(now);
        self
    }

    /// [`Harness::point`].
    fn point(&mut self, x: i32, y: i32) -> &mut Self {
        self.harness().point(x, y);
        self
    }

    /// [`Harness::click`].
    fn click(&mut self, x: i32, y: i32) -> &mut Self {
        self.harness().click(x, y);
        self
    }

    /// [`Harness::point_hit`].
    fn point_hit(&mut self, widget: WidgetKey, item: u32) -> &mut Self {
        self.harness().point_hit(widget, item);
        self
    }

    /// [`Harness::click_hit`].
    fn click_hit(&mut self, widget: WidgetKey, item: u32) -> &mut Self {
        self.harness().click_hit(widget, item);
        self
    }

    /// [`Harness::right_click`].
    fn right_click(&mut self, x: i32, y: i32) -> &mut Self {
        self.harness().right_click(x, y);
        self
    }

    /// [`Harness::click_holding`].
    fn click_holding(&mut self, x: i32, y: i32, held: &str) -> &mut Self {
        self.harness().click_holding(x, y, held);
        self
    }

    /// [`Harness::wheel`].
    fn wheel(&mut self, notches: i32) -> &mut Self {
        self.harness().wheel(notches);
        self
    }

    /// [`Harness::wheel_x`].
    fn wheel_x(&mut self, notches: i32) -> &mut Self {
        self.harness().wheel_x(notches);
        self
    }

    /// [`Harness::double_click`].
    fn double_click(&mut self, x: i32, y: i32) -> &mut Self {
        self.harness().double_click(x, y);
        self
    }

    /// [`Harness::hold_at`].
    fn hold_at(&mut self, x: i32, y: i32, seconds: f32) -> &mut Self {
        self.harness().hold_at(x, y, seconds);
        self
    }

    /// [`Harness::leave_pointer`].
    fn leave_pointer(&mut self) -> &mut Self {
        self.harness().leave_pointer();
        self
    }

    /// [`Harness::click_text`].
    fn click_text(&mut self, text: &str) -> &mut Self {
        self.harness().click_text(text);
        self
    }
}

#[cfg(test)]
mod tests;
