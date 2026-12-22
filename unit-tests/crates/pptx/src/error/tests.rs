use super::*;

#[test]
fn the_words_of_an_error_name_the_limit() {
    assert_eq!(Error::TooManySlides.to_string(), "a presentation holds at most 1000 slides");
    assert_eq!(Error::TooLarge.to_string(), "the presentation would be larger than 512 MiB");
}
