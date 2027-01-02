//! The textures of a game's images, without a window (ADR-0128 §5): none
//! at start, each made the first frame a sprite draws its image, from the
//! bytes the game's files give then. An image whose files give nothing
//! yet (on the web, its folder of the pack may not have arrived) is read
//! again the next frame that draws it; one whose bytes don't decode is
//! given up for the run, until a save under `--watch` makes it again.
//! A smaller size of an image (`shuyi_assets::image::sizes`) is a texture
//! of its own, made the first frame a sprite draws it, from the size a
//! pack holds or from the image's bytes. A recoloured copy of an image is kept beside it, made the first time a
//! sprite needs it. The last texture found is remembered, so a run of
//! sprites of one image looks it up once. Textures are never freed
//! (ADR-0128 §7). Test builds count the uploads and the lookups.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use shuyi_assets::image::ImageId;
use shuyi_assets::image::sizes::made_path;
use shuyi_assets::lighting::Light;

/// Reads a game's file by path: its bytes, or `None` if it has none (yet).
pub(crate) type Read = Box<dyn Fn(&str) -> Option<Cow<'static, [u8]>>>;

/// Why an image has no texture this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Missing {
    /// Its files gave nothing yet: read again the next frame that draws it.
    NotRead,
    /// Its bytes don't decode: given up. `Some` (why) the first time only,
    /// to log it once.
    Undecodable(Option<String>),
}

/// A recoloured copy of an image, for a sprite that isn't painted in the
/// image's own colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Recolour {
    /// Every pixel white, as see-through as it was: drawn tinted, it is
    /// the picture's silhouette in one colour (`Paint::Solid`).
    Silhouette,
    /// Every pixel grey and darker (`Paint::Dimmed`).
    Dimmed,
    /// Every pixel as it is in a light (`Paint::Shaded`).
    Shaded(Light),
}

/// The texture found last, and what it is of.
struct Last<T> {
    id: ImageId,
    size: Option<u32>,
    recolour: Option<Recolour>,
    texture: T,
}

impl<T> Last<T> {
    /// Whether it is `id`'s, at that size and recoloured so. A run of sprites has one path
    /// at one address, so its letters are compared only when that differs.
    fn is(&self, id: ImageId, size: Option<u32>, recolour: Option<Recolour>) -> bool {
        (core::ptr::eq(self.id.path(), id.path()) || self.id == id)
            && self.size == size
            && self.recolour == recolour
    }
}

/// The images' textures (`T` is macroquad's `Texture2D` in the renderer, a
/// handle cheap to clone, and anything in the tests).
pub(crate) struct ImageTextures<T> {
    read: Read,
    textures: HashMap<(ImageId, Option<u32>), T>,
    /// The file of each texture of [`textures`](Self::textures), for the
    /// recoloured copies.
    sources: HashMap<ImageId, Cow<'static, [u8]>>,
    /// The images whose bytes don't decode.
    undecodable: HashSet<ImageId>,
    /// The recoloured copies made so far, each from its image's file.
    /// `None` if one couldn't be made.
    recoloured: HashMap<(ImageId, Option<u32>, Recolour), Option<T>>,
    /// The texture found last. [`replace`](Self::replace) forgets it, as
    /// whatever drops a texture of the maps must.
    last: Option<Last<T>>,
    /// How many textures were made from what `read` gave.
    #[cfg(test)]
    uploads: u64,
    /// How many times a texture was looked for in the maps.
    #[cfg(test)]
    lookups: u64,
}

impl<T: Clone> ImageTextures<T> {
    /// No textures yet; each image's bytes will come from `read`.
    pub(crate) fn new(read: Read) -> Self {
        Self {
            read,
            textures: HashMap::new(),
            sources: HashMap::new(),
            undecodable: HashSet::new(),
            recoloured: HashMap::new(),
            last: None,
            #[cfg(test)]
            uploads: 0,
            #[cfg(test)]
            lookups: 0,
        }
    }

    /// The texture of `id` at its smaller size `size` (`None`: its own),
    /// or of that one's copy recoloured as `recolour`: the one made
    /// already, or one made now with `make` from the bytes the image's
    /// file gives and those a pack holds for the size, or why it has none.
    pub(crate) fn texture(
        &mut self,
        id: ImageId,
        size: Option<u32>,
        recolour: Option<Recolour>,
        make: impl Fn(&[u8], Option<&[u8]>, Option<Recolour>) -> Result<T, String>,
    ) -> Result<&T, Missing> {
        let last = match self.last.take() {
            Some(last) if last.is(id, size, recolour) => last,
            _ => Last {
                id,
                size,
                recolour,
                texture: match recolour {
                    None => self.own((id, size), make)?,
                    Some(recolour) => self.copy((id, size), recolour, make)?,
                },
            },
        };
        Ok(&self.last.insert(last).texture)
    }

    /// What a pack holds for size `size` of `id`, if anything.
    fn packed(&self, (id, size): (ImageId, Option<u32>)) -> Option<Cow<'static, [u8]>> {
        size.and_then(|side| (self.read)(&made_path(id.path(), side)))
    }

    /// `id`'s own texture at `size`, from the map or made now.
    fn own(
        &mut self,
        (id, size): (ImageId, Option<u32>),
        make: impl Fn(&[u8], Option<&[u8]>, Option<Recolour>) -> Result<T, String>,
    ) -> Result<T, Missing> {
        #[cfg(test)]
        {
            self.lookups += 1;
        }
        if let Some(texture) = self.textures.get(&(id, size)) {
            return Ok(texture.clone());
        }
        if self.undecodable.contains(&id) {
            return Err(Missing::Undecodable(None));
        }
        let source = match self.sources.get(&id) {
            Some(source) => source.clone(),
            None => (self.read)(id.path()).ok_or(Missing::NotRead)?,
        };
        #[cfg(test)]
        {
            self.uploads += 1;
        }
        match make(&source, self.packed((id, size)).as_deref(), None) {
            Ok(texture) => {
                self.textures.insert((id, size), texture.clone());
                self.sources.insert(id, source);
                Ok(texture)
            }
            Err(e) => {
                self.undecodable.insert(id);
                Err(Missing::Undecodable(Some(e)))
            }
        }
    }

    /// `id`'s copy at `size` recoloured as `recolour`, from the map or
    /// made now, its own texture first.
    fn copy(
        &mut self,
        (id, size): (ImageId, Option<u32>),
        recolour: Recolour,
        make: impl Fn(&[u8], Option<&[u8]>, Option<Recolour>) -> Result<T, String>,
    ) -> Result<T, Missing> {
        #[cfg(test)]
        {
            self.lookups += 1;
        }
        let copy = if let Some(copy) = self.recoloured.get(&(id, size, recolour)) {
            copy.clone()
        } else {
            self.own((id, size), &make)?;
            let packed = self.packed((id, size));
            let source = self.sources.get(&id);
            let copy =
                source.and_then(|source| make(source, packed.as_deref(), Some(recolour)).ok());
            self.recoloured.insert((id, size, recolour), copy.clone());
            copy
        };
        copy.ok_or(Missing::Undecodable(None))
    }

    /// `id`'s texture, if it has one.
    #[cfg(test)]
    pub(crate) fn get(&self, id: ImageId) -> Option<&T> {
        self.textures.get(&(id, None))
    }

    /// The file `id`'s texture was made from, if it has one.
    #[cfg(test)]
    pub(crate) fn source(&self, id: ImageId) -> Option<&[u8]> {
        self.sources.get(&id).map(AsRef::as_ref)
    }

    /// Puts `texture`, made from `source`, as `id`'s (a picture saved
    /// under `--watch`): one that didn't decode does now. Its recoloured
    /// copies are made again as sprites next need them.
    pub(crate) fn replace(&mut self, id: ImageId, texture: T, source: Cow<'static, [u8]>) {
        self.textures.retain(|(image, _), _| *image != id);
        self.textures.insert((id, None), texture);
        self.sources.insert(id, source);
        self.undecodable.remove(&id);
        self.recoloured.retain(|(image, ..), _| *image != id);
        self.last = None;
    }

    /// How many textures were made from what the files gave.
    #[cfg(test)]
    pub(crate) fn uploads(&self) -> u64 {
        self.uploads
    }

    /// How many times a texture was looked for in the maps.
    #[cfg(test)]
    pub(crate) fn lookups(&self) -> u64 {
        self.lookups
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use shuyi_assets::image::{ImageInfo, ImageTable};

    use super::*;

    /// A picture's bytes in the tests, a recoloured copy's with its name
    /// after them: decodes unless it is `b"bad"`, and has no dimmed copy
    /// if it is `b"plain"`.
    fn make(
        bytes: &[u8],
        packed: Option<&[u8]>,
        recolour: Option<Recolour>,
    ) -> Result<Vec<u8>, String> {
        if bytes == b"bad" || (bytes == b"plain" && recolour == Some(Recolour::Dimmed)) {
            return Err("not a picture".to_owned());
        }
        let name = recolour.map_or_else(String::new, |recolour| format!(" {recolour:?}"));
        Ok([bytes, packed.unwrap_or_default(), name.as_bytes()].concat())
    }

    /// Two images, `a.png` and `b.png`.
    fn two() -> (ImageId, ImageId) {
        let info = ImageInfo::new(1, 1);
        let table = ImageTable::new([("a.png", info), ("b.png", info)].into());
        (table.id("a.png").unwrap(), table.id("b.png").unwrap())
    }

    #[test]
    fn a_texture_is_made_the_first_frame_its_image_is_drawn_and_kept() {
        let (a, b) = two();
        let mut textures = ImageTextures::new(Box::new(|path| Some(Cow::Owned(path.into()))));
        // Frames 0 and 1 draw nothing: nothing is made.
        assert_eq!(textures.uploads(), 0);
        assert!(textures.get(a).is_none() && textures.get(b).is_none());
        // Frame 2 draws `a`, frames 3 to 5 draw it again.
        for _ in 2..6 {
            assert_eq!(textures.texture(a, None, None, make).unwrap(), b"a.png");
        }
        assert_eq!(textures.uploads(), 1);
        assert!(textures.get(a).is_some() && textures.get(b).is_none());
        assert_eq!(textures.source(a), Some(&b"a.png"[..]));
    }

    #[test]
    fn an_image_whose_bytes_arrive_at_frame_n_is_drawn_from_frame_n() {
        let (a, _) = two();
        let frame = Rc::new(Cell::new(0));
        let now = Rc::clone(&frame);
        let read: Read = Box::new(move |_| (now.get() >= 3).then_some(Cow::Borrowed(b"late")));
        let mut textures = ImageTextures::new(read);
        for n in 0..5 {
            frame.set(n);
            let drawn = textures.texture(a, None, None, make);
            if n < 3 {
                assert_eq!(drawn, Err(Missing::NotRead), "frame {n}");
            } else {
                assert_eq!(drawn.unwrap(), b"late", "frame {n}");
            }
        }
        assert_eq!(textures.uploads(), 1);
    }

    #[test]
    fn an_image_that_does_not_decode_is_given_up_and_reported_once() {
        let (a, _) = two();
        let reads = Rc::new(Cell::new(0));
        let count = Rc::clone(&reads);
        let read: Read = Box::new(move |_| {
            count.set(count.get() + 1);
            Some(Cow::Borrowed(b"bad"))
        });
        let mut textures = ImageTextures::new(read);
        assert_eq!(
            textures.texture(a, None, None, make),
            Err(Missing::Undecodable(Some("not a picture".to_owned())))
        );
        for _ in 0..3 {
            assert_eq!(
                textures.texture(a, None, None, make),
                Err(Missing::Undecodable(None))
            );
        }
        assert_eq!((reads.get(), textures.uploads()), (1, 1));
        // A save that decodes makes it again.
        textures.replace(a, b"fixed".to_vec(), Cow::Borrowed(b"fixed"));
        assert_eq!(textures.texture(a, None, None, make).unwrap(), b"fixed");
        assert_eq!(textures.source(a), Some(&b"fixed"[..]));
    }

    /// Textures whose files hold their own paths.
    fn named() -> ImageTextures<Vec<u8>> {
        ImageTextures::new(Box::new(|path| Some(Cow::Owned(path.into()))))
    }

    #[test]
    fn a_run_of_sprites_of_one_image_looks_it_up_once() {
        let (a, b) = two();
        let mut textures = named();
        for _ in 0..1000 {
            assert_eq!(textures.texture(a, None, None, make).unwrap(), b"a.png");
        }
        assert_eq!((textures.lookups(), textures.uploads()), (1, 1));
        // Two in turn: one lookup a sprite.
        for _ in 0..500 {
            assert_eq!(textures.texture(b, None, None, make).unwrap(), b"b.png");
            assert_eq!(textures.texture(a, None, None, make).unwrap(), b"a.png");
        }
        assert_eq!((textures.lookups(), textures.uploads()), (1001, 2));
        // The same path at another address is the same image.
        let path: &'static str = Box::leak("a.png".to_owned().into_boxed_str());
        let table = ImageTable::new([(path, ImageInfo::new(1, 1))].into());
        let other = table.id("a.png").unwrap();
        assert!(!core::ptr::eq(other.path(), a.path()));
        assert_eq!(textures.texture(other, None, None, make).unwrap(), b"a.png");
        assert_eq!(textures.lookups(), 1001);
    }

    #[test]
    fn a_recoloured_copy_is_made_once_and_its_run_looks_it_up_once() {
        let (a, _) = two();
        let mut textures = named();
        let dimmed = Some(Recolour::Dimmed);
        for _ in 0..1000 {
            let copy = textures.texture(a, None, dimmed, make).unwrap();
            assert_eq!(copy, b"a.png Dimmed");
        }
        // The copy, then the image it is made from.
        assert_eq!((textures.lookups(), textures.uploads()), (2, 1));
        assert_eq!(textures.texture(a, None, None, make).unwrap(), b"a.png");
        assert_eq!(
            textures.texture(a, None, dimmed, make).unwrap(),
            b"a.png Dimmed"
        );
        assert_eq!((textures.lookups(), textures.uploads()), (4, 1));
    }

    #[test]
    fn a_copy_that_cant_be_made_is_given_up_and_its_image_still_drawn() {
        let (a, _) = two();
        let mut textures = ImageTextures::new(Box::new(|_| Some(Cow::Borrowed(b"plain"))));
        for _ in 0..2 {
            let copy = textures.texture(a, None, Some(Recolour::Dimmed), make);
            assert_eq!(copy, Err(Missing::Undecodable(None)));
            assert_eq!(textures.texture(a, None, None, make).unwrap(), b"plain");
        }
        assert_eq!(textures.uploads(), 1);
    }

    /// Every sequence of five steps, each a draw of one of two images in
    /// its own colours or dimmed, or a save of one of them: the texture
    /// given is always of the bytes the image has then.
    #[test]
    fn the_texture_given_is_the_one_the_maps_hold_after_any_draws_and_saves() {
        const LENGTH: u32 = 5;
        let (a, b) = two();
        for sequence in 0..6_u32.pow(LENGTH) {
            let mut textures = named();
            let mut now = [b"a.png".to_vec(), b"b.png".to_vec()];
            for step in 0..LENGTH {
                let action = sequence / 6_u32.pow(step) % 6;
                let (id, held) = if action % 2 == 0 {
                    (a, &mut now[0])
                } else {
                    (b, &mut now[1])
                };
                if action >= 4 {
                    *held = format!("saved at {step}").into_bytes();
                    textures.replace(id, held.clone(), Cow::Owned(held.clone()));
                    continue;
                }
                let recolour = (action >= 2).then_some(Recolour::Dimmed);
                let drawn = textures.texture(id, None, recolour, make).unwrap().clone();
                assert_eq!(
                    drawn,
                    make(held, None, recolour).unwrap(),
                    "{sequence}, {step}"
                );
                if recolour.is_none() {
                    assert_eq!(textures.get(id), Some(&drawn), "{sequence}, {step}");
                }
            }
        }
    }

    #[test]
    fn each_size_is_a_texture_of_its_own_made_from_what_the_pack_holds() {
        let (a, _) = two();
        let mut textures = named();
        let (small, dimmed) = (Some(16), Some(Recolour::Dimmed));
        for _ in 0..3 {
            assert_eq!(textures.texture(a, None, None, make).unwrap(), b"a.png");
            let drawn = textures.texture(a, small, None, make).unwrap();
            assert_eq!(drawn, b"a.pnga.png@16");
            let copy = textures.texture(a, small, dimmed, make).unwrap();
            assert_eq!(copy, b"a.pnga.png@16 Dimmed");
        }
        assert_eq!(textures.uploads(), 2);
        // A save drops every size of the image.
        textures.replace(a, b"new".to_vec(), Cow::Borrowed(b"new"));
        let drawn = textures.texture(a, small, None, make).unwrap();
        assert_eq!(drawn, b"newa.png@16");
        assert_eq!(textures.uploads(), 3);
    }
}
