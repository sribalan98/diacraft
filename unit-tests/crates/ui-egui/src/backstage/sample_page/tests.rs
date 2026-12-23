use super::*;

#[test]
fn the_cards_follow_the_engines_list() {
    let list = json!({"samples": [
        {"id": "a", "name": "Alpha", "description": "d"},
        {"name": "No id"},
        {"id": "c"},
        {"id": "b", "name": "Beta"},
    ]});
    let cards = cards_from(&list);
    assert_eq!(cards.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!((cards[0].name.as_str(), cards[0].description.as_str(), cards[1].description.as_str()), ("Alpha", "d", ""));
    assert!(cards_from(&json!({})).is_empty() && cards_from(&json!({"samples": 1})).is_empty());
    let many: Vec<Value> = (0..MAX_SAMPLES + 9).map(|n| json!({"id": format!("s{n}"), "name": "S"})).collect();
    assert_eq!(cards_from(&json!({ "samples": many })).len(), MAX_SAMPLES);
}

/// Every built-in sample draws a picture that shows something: a script that failed would leave a tile with bare paper.
#[test]
fn every_sample_draws_a_picture() {
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let ctx = Context::default();
    let mut renderer = Renderer::new();
    for found in &sample::SAMPLES {
        let picture = draw_picture(&app, &ctx, &mut renderer, found.id, 132).unwrap_or_else(|| panic!("{}: no picture", found.id));
        assert!(picture.size()[0] > 60 && picture.size()[1] > 40, "{}: {:?}", found.id, picture.size());
    }
    assert!(draw_picture(&app, &ctx, &mut renderer, "nothing", 132).is_none());
}

#[test]
fn sample_pictures_of_another_width_are_let_go() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let ctx = Context::default();
    let cards = app.sample_cards();
    for pixels in [132, 200] {
        for _ in cards.iter() {
            app.draw_next_sample(&ctx, &cards, pixels);
        }
    }
    assert!(!cards.is_empty());
    assert_eq!(app.ui.new_page.samples.pictures.len(), cards.len(), "one set of pictures is kept");
}
