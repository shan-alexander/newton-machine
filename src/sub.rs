//! Subscriptions as data. Listeners exist only while the configuration needs them.
//!
//! Elm already got this right: `subscriptions` is a pure function of the current
//! model. When a Newton machine is `Locked`, the host should see a smaller `Sub`
//! and drop timers it no longer requested.
//!
// rustbrain: [[docs/concepts/subscriptions]]

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// A description of ongoing listeners the host should maintain.
///
/// `L` is the author's listener vocabulary (`BarFeed`, `FillFeed`, `Clock`, …).
/// The runtime maps listeners to `Msg` values. This type never holds closures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Sub<L> {
    /// Listen to nothing.
    #[default]
    None,
    /// One listener.
    Single(L),
    /// Several listeners.
    #[cfg(feature = "alloc")]
    #[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
    Many(Vec<L>),
}

impl<L> Sub<L> {
    /// Listen to nothing.
    #[inline]
    pub const fn none() -> Self {
        Self::None
    }

    /// One listener.
    #[inline]
    pub const fn single(listener: L) -> Self {
        Self::Single(listener)
    }

    /// Several listeners. Without `alloc`, only `single` / `none` exist.
    #[cfg(feature = "alloc")]
    pub fn many(items: impl IntoIterator<Item = L>) -> Self {
        let v: alloc::vec::Vec<L> = items.into_iter().collect();
        match v.len() {
            0 => Self::None,
            1 => Self::Single(v.into_iter().next().expect("len 1")),
            _ => Self::Many(v),
        }
    }

    /// The same normal form as [`Sub::many`]: no `Many` with fewer than two
    /// listeners. Takes the `Vec` as is, without copying it.
    #[cfg(feature = "alloc")]
    fn from_vec(mut v: Vec<L>) -> Self {
        match v.len() {
            0 => Self::None,
            1 => Self::Single(v.pop().expect("len 1")),
            _ => Self::Many(v),
        }
    }

    /// Borrowed listeners in document order.
    pub fn iter(&self) -> SubIter<'_, L> {
        match self {
            Self::None => SubIter {
                one: None,
                #[cfg(feature = "alloc")]
                rest: None,
            },
            Self::Single(l) => SubIter {
                one: Some(l),
                #[cfg(feature = "alloc")]
                rest: None,
            },
            #[cfg(feature = "alloc")]
            Self::Many(v) => SubIter {
                one: None,
                rest: Some(v.iter()),
            },
        }
    }

    /// True when no listeners are requested.
    #[inline]
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// How many listeners the host should maintain.
    pub fn len(&self) -> usize {
        match self {
            Self::None => 0,
            Self::Single(_) => 1,
            #[cfg(feature = "alloc")]
            Self::Many(v) => v.len(),
        }
    }

    /// True when [`Sub::len`] is 0.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Concatenate listener bags. Two non-empty bags require `alloc`.
    ///
    /// When either side already holds a `Vec`, that buffer is reused, so a chain
    /// of `and` calls (as in [`Sub::diff`]) grows one buffer instead of copying
    /// every listener on each call.
    ///
    /// ```
    /// use newton_machine::Sub;
    ///
    /// assert_eq!(Sub::none().and(Sub::single("clock")), Sub::single("clock"));
    /// # #[cfg(feature = "alloc")]
    /// # {
    /// let s = Sub::single("clock").and(Sub::many(["feed", "keys"]));
    /// assert_eq!(s.iter().copied().collect::<Vec<_>>(), ["clock", "feed", "keys"]);
    /// # }
    /// ```
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::None, x) | (x, Self::None) => x,
            #[cfg(feature = "alloc")]
            (a, b) => Self::and_both(a, b),
            #[cfg(not(feature = "alloc"))]
            (Self::Single(_), Self::Single(_)) => {
                panic!("Sub::and of two listeners needs feature `alloc`")
            }
        }
    }

    /// [`Sub::and`] when both sides may hold listeners. Kept out of line so the
    /// common `None` cases stay as small as they were.
    #[cfg(feature = "alloc")]
    fn and_both(a: Self, b: Self) -> Self {
        match (a, b) {
            (Self::None, x) | (x, Self::None) => x,
            (Self::Many(mut xs), b) => {
                match b {
                    Self::None => {}
                    Self::Single(x) => xs.push(x),
                    Self::Many(ys) => xs.extend(ys),
                }
                Self::from_vec(xs)
            }
            (Self::Single(x), Self::Many(mut ys)) => {
                ys.insert(0, x);
                Self::from_vec(ys)
            }
            (Self::Single(x), Self::Single(y)) => Self::Many(alloc::vec![x, y]),
        }
    }

    /// True if `needle` is among the requested listeners.
    pub fn contains(&self, needle: &L) -> bool
    where
        L: PartialEq,
    {
        self.iter().any(|l| l == needle)
    }

    /// Elm host diff: listeners to **start** (`new` \ `self`) and **stop**
    /// (`self` \ `new`). Equality is [`PartialEq`] on `L`, not pointer
    /// identity. Duplicates are treated as a set: a listener that two
    /// [`And`](crate::And) regions both request is started once, and stopped
    /// once when neither requests it.
    ///
    /// More than one start or stop atom at once needs `alloc` (same as
    /// [`Sub::and`]).
    ///
    /// ```
    /// use newton_machine::Sub;
    ///
    /// let off = Sub::none();
    /// let on = Sub::single("clock");
    /// assert_eq!(off.diff(&on).start, on);
    /// assert_eq!(on.diff(&off).stop, on);
    /// assert!(on.diff(&on).start.is_none());
    /// ```
    pub fn diff(&self, new: &Self) -> Diff<L>
    where
        L: PartialEq + Clone,
    {
        let mut start = Self::none();
        let mut stop = Self::none();
        for l in new.iter() {
            if !self.contains(l) && !start.contains(l) {
                start = start.and(Self::single(l.clone()));
            }
        }
        for l in self.iter() {
            if !new.contains(l) && !stop.contains(l) {
                stop = stop.and(Self::single(l.clone()));
            }
        }
        Diff { start, stop }
    }
}

/// Result of [`Sub::diff`]: host should start `start` and stop `stop`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff<L> {
    /// In `new` but not in the previous bag.
    pub start: Sub<L>,
    /// In the previous bag but not in `new`.
    pub stop: Sub<L>,
}

/// Borrowed iterator over [`Sub`] listeners.
pub struct SubIter<'a, L> {
    one: Option<&'a L>,
    #[cfg(feature = "alloc")]
    rest: Option<core::slice::Iter<'a, L>>,
}

impl<'a, L> Iterator for SubIter<'a, L> {
    type Item = &'a L;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(l) = self.one.take() {
            return Some(l);
        }
        #[cfg(feature = "alloc")]
        if let Some(ref mut rest) = self.rest {
            return rest.next();
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::Sub;

    #[test]
    fn diff_none_to_one() {
        let old = Sub::<&str>::none();
        let new = Sub::single("clock");
        let d = old.diff(&new);
        assert_eq!(d.start, Sub::single("clock"));
        assert!(d.stop.is_none());
    }

    #[test]
    fn diff_one_to_none() {
        let old = Sub::single("clock");
        let new = Sub::<&str>::none();
        let d = old.diff(&new);
        assert!(d.start.is_none());
        assert_eq!(d.stop, Sub::single("clock"));
    }

    #[test]
    fn diff_unchanged() {
        let s = Sub::single("clock");
        let d = s.diff(&s);
        assert!(d.start.is_none());
        assert!(d.stop.is_none());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn diff_swap() {
        let old = Sub::many(["clock", "feed"]);
        let new = Sub::many(["feed", "keys"]);
        let d = old.diff(&new);
        assert!(d.start.contains(&"keys"));
        assert!(!d.start.contains(&"feed"));
        assert!(d.stop.contains(&"clock"));
        assert!(!d.stop.contains(&"feed"));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn diff_treats_duplicates_as_a_set() {
        // Two And regions that each ask for the clock.
        let both = Sub::single("clock").and(Sub::single("clock"));
        let one = Sub::single("clock");
        let none = Sub::none();

        assert_eq!(none.diff(&both).start, one);
        assert_eq!(both.diff(&none).stop, one);

        // One region leaves: the other still needs the clock.
        let left = both.diff(&one);
        assert!(left.start.is_none());
        assert!(left.stop.is_none());

        let mixed = Sub::many(["clock", "feed", "clock", "keys", "feed"]);
        assert_eq!(
            none.diff(&mixed).start,
            Sub::many(["clock", "feed", "keys"])
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn and_keeps_order_for_every_shape() {
        let names = |s: &Sub<u8>| s.iter().copied().collect::<alloc::vec::Vec<_>>();
        let one = |x| Sub::single(x);
        let many = |xs: &[u8]| Sub::many(xs.iter().copied());
        assert_eq!(names(&one(1).and(one(2))), [1, 2]);
        assert_eq!(names(&one(1).and(many(&[2, 3]))), [1, 2, 3]);
        assert_eq!(names(&many(&[1, 2]).and(one(3))), [1, 2, 3]);
        assert_eq!(names(&many(&[1, 2]).and(many(&[3, 4]))), [1, 2, 3, 4]);
        assert_eq!(Sub::<u8>::none().and(Sub::none()), Sub::none());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn and_normalizes_hand_built_bags_like_many() {
        // `Many` is public, so a caller can build one with fewer than two listeners.
        let empty = Sub::<u8>::Many(alloc::vec::Vec::new());
        assert_eq!(empty.clone().and(Sub::single(1)), Sub::single(1));
        assert_eq!(Sub::single(1).and(empty), Sub::single(1));
        let lone = Sub::Many(alloc::vec![1u8]);
        assert_eq!(lone.and(Sub::single(2)), Sub::many([1, 2]));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn and_appends_into_the_existing_buffer() {
        let mut v = alloc::vec::Vec::with_capacity(16);
        v.extend([0u8, 1]);
        let ptr = v.as_ptr();
        let mut s = Sub::Many(v);
        for i in 2..16 {
            s = s.and(Sub::single(i));
        }
        match &s {
            Sub::Many(v) => {
                assert_eq!(v.as_ptr(), ptr, "no new buffer");
                assert_eq!(v.len(), 16);
            }
            other => panic!("expected Many, got {other:?}"),
        }
    }
}
