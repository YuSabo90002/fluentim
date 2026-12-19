//! `#[implement]` requires COM objects to be `Send + Sync`. The text
//! service's objects are apartment-threaded: TSF creates and calls them on
//! one UI thread (registered `ThreadingModel = Apartment`), so their state
//! lives in this wrapper, which is never touched from another thread.

pub struct Sta<T>(T);

impl<T> Sta<T> {
    pub fn new(value: T) -> Sta<T> {
        Sta(value)
    }
}

impl<T> std::ops::Deref for Sta<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

// SAFETY: see the module comment; the object is only used on the apartment
// thread that created it.
unsafe impl<T> Send for Sta<T> {}
// SAFETY: as above.
unsafe impl<T> Sync for Sta<T> {}
