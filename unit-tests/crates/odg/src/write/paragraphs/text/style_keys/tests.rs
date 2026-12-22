use super::*;

/// The one walk of the index of styles counts every key it asks about, whatever it keeps, and the counts add up.
#[test]
fn a_walk_of_the_index_of_styles_counts_each_key_it_asks_about() {
    let mut keys = StyleKeys::new((0..5).map(|k| (format!("key{k}"), k)).collect());
    assert_eq!((keys.len(), keys.walked), (5, 0), "it reads as the map it holds, and no walk has been made");
    keys.retain(|_, place| *place != 2);
    assert_eq!((keys.len(), keys.walked, keys.get("key2")), (4, 5, None), "a key dropped, five asked about");
    keys.retain(|_, _| true);
    assert_eq!((keys.len(), keys.walked), (4, 9), "four more asked about, none dropped");
    keys.retain(|_, _| false);
    assert_eq!((keys.len(), keys.walked), (0, 13));
    assert_eq!(StyleKeys::default().walked, 0);
}
