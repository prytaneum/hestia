use crate::java::{RuntimeId, Vendor};

pub(crate) fn select<'a, T>(
    candidates: &'a [T],
    order: &[Vendor],
    preferred: Option<&RuntimeId>,
    identify: impl Fn(&T) -> (Vendor, &RuntimeId),
) -> Option<&'a T> {
    order.iter().find_map(|vendor| {
        let mut of_vendor = candidates
            .iter()
            .filter(|candidate| identify(candidate).0 == *vendor)
            .peekable();
        let first = of_vendor.peek().copied();
        of_vendor
            .find(|candidate| Some(identify(candidate).1) == preferred)
            .or(first)
    })
}
