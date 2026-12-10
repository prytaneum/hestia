/// `From` between two enums whose variants share their names.
macro_rules! map_variants {
    ($from:ty => $to:ty { $($variant:ident),+ $(,)? }) => {
        impl From<$from> for $to {
            fn from(value: $from) -> Self {
                match value { $(<$from>::$variant => <$to>::$variant),+ }
            }
        }
    };
}

/// [`map_variants!`] in both directions.
macro_rules! mirror {
    ($left:ty, $right:ty { $($variant:ident),+ $(,)? }) => {
        map_variants!($left => $right { $($variant),+ });
        map_variants!($right => $left { $($variant),+ });
    };
}

/// Adds the named interfaces of a package's bindings to the linker.
macro_rules! add_to_linker {
    ($linker:expr, $($interface:ident),+) => {
        Ok::<(), wasmtime::Error>(())
            $(.and_then(|()| {
                $interface::add_to_linker::<State, HasSelf<State>>($linker, |state| state)
            }))+
            .map_err(SandboxError::Engine)
    };
}
