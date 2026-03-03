use reactive_stores::Store;

struct Wrapper<T> {
    foo: T,
}

// This blanket impl is analogous to bevy_ecs's:
// impl<'w, 'a, T: Resource> IntoIterator for &'a Res<'w, T>
// where &'a T: IntoIterator
//
// The `where &'a T: IntoIterator` bound creates infinite recursion:
// checking &Wrapper<X>: IntoIterator requires &X: IntoIterator,
// so if X = Wrapper<Y>, we need &Wrapper<Y>: IntoIterator, which
// requires &Y: IntoIterator, and so on forever.
impl<'a, T> IntoIterator for &'a Wrapper<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        (&self.foo).into_iter()
    }
}

// The Store derive creates KeyedSubfield which has bound:
// `for<'a> &'a T: IntoIterator`
// This causes infinite recursion checking:
// Wrapper<_>, Wrapper<Wrapper<_>>, Wrapper<Wrapper<Wrapper<_>>>, ...
#[derive(Store)]
struct Bar {
    #[store(key: usize = |x| *x as usize)]
    baz: Vec<f32>,
}