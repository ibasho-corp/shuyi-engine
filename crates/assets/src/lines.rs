//! Where an asset's parts were written, kept beside it: no part of the
//! asset itself.

/// Lines of a source file kept in an asset for the messages of its later
/// checks. Two are always equal, so an asset read from a pack, whose
/// binary form leaves them out, equals the one read from its text: a
/// problem of a baked asset names its file and no line.
#[derive(Debug, Clone, Default)]
pub(crate) struct Lines<T>(pub(crate) T);

impl<T> PartialEq for Lines<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for Lines<T> {}
