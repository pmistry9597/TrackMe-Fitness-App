// Counterpart to ResolveIdOnSource for iterating over ranges
pub trait IterateOverRangeOnSource<'a> : Sized {
    type KeyType : 'a;
    type ValueType: 'a;
    type Source;

    fn iterate_over(self, source: &'a Self::Source) -> Option<impl Iterator<Item = (&'a Self::KeyType, &'a Self::ValueType)>>;
}