use strum::IntoEnumIterator;

pub trait ErrorCode: Copy + Into<&'static str> + IntoEnumIterator {
    const DOMAIN: &'static str;

    fn key(self) -> String {
        format!("{}.{}", Self::DOMAIN, Into::<&'static str>::into(self))
    }

    fn keys() -> Vec<String> {
        Self::iter().map(Self::key).collect()
    }
}
