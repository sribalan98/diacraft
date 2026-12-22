use super::*;

const PALETTE: [&str; 60] = [
    "#ffffff", "#e3e3e3", "#c6c6c6", "#aaaaaa", "#8e8e8e", "#717171", "#555555", "#393939", "#1c1c1c", "#000000", "#f4cdcd", "#f4e4cd", "#ecf4cd",
    "#d4f4cd", "#cdf4dc", "#cdf4f4", "#cddcf4", "#d4cdf4", "#eccdf4", "#f4cde4", "#e68989", "#e6c189", "#d3e689", "#9ce689", "#89e6ae", "#89e6e6",
    "#89aee6", "#9c89e6", "#d389e6", "#e689c1", "#d74242", "#d79b42", "#b9d742", "#5fd742", "#42d77d", "#42d7d7", "#427dd7", "#5f42d7", "#b942d7",
    "#d7429b", "#a82424", "#a87324", "#8ea824", "#3ea824", "#24a859", "#24a8a8", "#2459a8", "#3e24a8", "#8e24a8", "#a82473", "#6d1717", "#6d4b17",
    "#5c6d17", "#286d17", "#176d3a", "#176d6d", "#173a6d", "#28176d", "#5c176d", "#6d174b",
];

#[test]
fn palette_colours_are_the_greys_and_five_rows_of_hues() {
    let hex: Vec<String> = palette_colours().into_iter().map(Rgb::hex).collect();
    assert_eq!(hex, PALETTE);
}
