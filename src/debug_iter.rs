pub trait InspectCollected: Iterator {
    /// Collects all items, calls the callback with the full collected slice,
    /// then yields all items again as before.
    fn inspect_collected<F>(self, callback: F) -> InspectCollectedAdapter<Self, F>
    where
        Self: Sized,
        F: Fn(&[Self::Item]),
    {
        InspectCollectedAdapter {
            state: InspectCollectedState::NotCollected {
                iter: self,
                callback,
            },
        }
    }
}

impl<I: Iterator + Sized> InspectCollected for I {}

enum InspectCollectedState<I, F, T> {
    NotCollected {
        iter: I,
        callback: F,
    },
    Yielding { collected_iter: std::vec::IntoIter<T> },
    Done,
}

/// Adapter that collects all items, invokes a callback, then yields them.
pub struct InspectCollectedAdapter<I, F> 
where I: Iterator,
{
    state: InspectCollectedState<I, F, I::Item>,
}

impl<I, F> Iterator for InspectCollectedAdapter<I, F>
where
    I: Iterator,
    F: Fn(&[I::Item]),
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        // Lasy collect the items and call the callback
        if let InspectCollectedState::NotCollected { iter, callback } = &mut self.state {
            let collected = Vec::from_iter(iter.by_ref());
            callback(&collected);
            self.state = if collected.is_empty() {
                InspectCollectedState::Done
            } else {
                InspectCollectedState::Yielding {
                    collected_iter: collected.into_iter(),
                }
            };
        }

        match &mut self.state {
            InspectCollectedState::Yielding { collected_iter } => {
                collected_iter.next().or_else(|| {
                    self.state = InspectCollectedState::Done;
                    None
                })
            }
            InspectCollectedState::Done | InspectCollectedState::NotCollected { .. } => None,
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.state {
            InspectCollectedState::NotCollected { iter, .. } => iter.size_hint(),
            InspectCollectedState::Yielding { collected_iter } => collected_iter.size_hint(),
            InspectCollectedState::Done => (0, Some(0)),
        }
    }
}
