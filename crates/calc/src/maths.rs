//! The functions of the maths library that a formula asks for: the sine family, the angles, powers and logarithms.
//!
//! **A program asks the system's library**, as it always did. Each system's rounds the last digit its own way, which no one sees in a drawing, but a stencil file is known by its SHA-256,
//! so one other digit is another file. So the code that works out the masters of the stencil files does it in `portably`: there the functions are those of the `libm`
//! crate, whose plain arithmetic gives the same digits on every machine. Only a build that makes stencil files has it (the feature `portable-maths`); a shipped program does not.

#[cfg(feature = "portable-maths")]
mod portable {
    use std::cell::Cell;

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
    }

    /// Puts back what was there before, when the work ends and when it panics.
    struct Before(bool);

    impl Drop for Before {
        fn drop(&mut self) {
            ON.set(self.0);
        }
    }

    pub(super) fn on() -> bool {
        ON.get()
    }

    /// Runs `work` on this thread with the functions that give the same digits on every machine.
    pub fn portably<T>(work: impl FnOnce() -> T) -> T {
        let _before = Before(ON.replace(true));
        work()
    }
}

#[cfg(feature = "portable-maths")]
pub use portable::portably;

macro_rules! of_one_number {
    ($($name:ident: $of_std:ident, $of_libm:ident;)*) => {
        $(pub(crate) fn $name(x: f64) -> f64 {
            #[cfg(feature = "portable-maths")]
            if portable::on() {
                return libm::$of_libm(x);
            }
            x.$of_std()
        })*
    };
}

of_one_number! {
    sin: sin, sin;
    cos: cos, cos;
    tan: tan, tan;
    sinh: sinh, sinh;
    cosh: cosh, cosh;
    tanh: tanh, tanh;
    asin: asin, asin;
    acos: acos, acos;
    atan: atan, atan;
    ln: ln, log;
    log10: log10, log10;
}

pub(crate) fn sin_cos(x: f64) -> (f64, f64) {
    #[cfg(feature = "portable-maths")]
    if portable::on() {
        return libm::sincos(x);
    }
    x.sin_cos()
}

pub(crate) fn hypot(x: f64, y: f64) -> f64 {
    #[cfg(feature = "portable-maths")]
    if portable::on() {
        return libm::hypot(x, y);
    }
    x.hypot(y)
}

pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    #[cfg(feature = "portable-maths")]
    if portable::on() {
        return libm::atan2(y, x);
    }
    y.atan2(x)
}

pub(crate) fn pow(base: f64, exponent: f64) -> f64 {
    #[cfg(feature = "portable-maths")]
    if portable::on() {
        // A square, the power nearly every formula asks for, is one multiplication: the nearest number there is.
        return if exponent == 2.0 { base * base } else { libm::pow(base, exponent) };
    }
    base.powf(exponent)
}

#[cfg(all(test, feature = "portable-maths"))]
#[path = "../../../unit-tests/crates/calc/src/maths/tests.rs"]
mod tests;
