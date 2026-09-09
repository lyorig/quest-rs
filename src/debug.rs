#[macro_export]
macro_rules! dprintln {
    ($($arg:tt)*) => {
        sandlot::log!($($arg)*)
    };
}
