use std::backtrace::Backtrace;

pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        tracing::error!(
            thread = thread.name().unwrap_or("<unnamed>"),
            backtrace = %Backtrace::force_capture(),
            "{info}"
        );
        default(info);
    }));
}
