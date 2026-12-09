// pub trait IteratorExt<T>: Iterator<Item = T> {
pub trait IteratorExtEq<T>: Iterator<Item = T>
where
    T: PartialEq,
{
    /// Checks if all elements are identical:
    ///
    /// ```rust
    /// # use helpers::iterator::IteratorExtEq as _;
    /// assert!([1, 1, 1].iter().all_eq().unwrap());
    /// assert!(![1, 2, 3].iter().all_eq().unwrap());
    /// ```
    /// Returns `None` for an empty iterator
    ///
    /// ```rust
    /// # use helpers::iterator::IteratorExtEq as _;
    /// assert!(std::iter::empty::<()>().all_eq().is_none());
    /// ```
    fn all_eq(&mut self) -> Option<bool>
    where
        Self: Sized,
    {
        let first = self.next()?;
        Some(self.all(|i| i == first))
    }
}

impl<I, T> IteratorExtEq<T> for I
where
    I: Iterator<Item = T>,
    T: PartialEq,
{
}
