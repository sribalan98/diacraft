//! The phases of reading one shape element into the shape, its cells and its `.odg` data.

use std::sync::Arc;

use diacraft_doc::{Kept, Row, Shape, ShapeType, Sheet};

use super::super::super::alt;
use super::super::super::connectors::{self};
use super::super::super::extrude;
use super::super::super::text;
use super::super::{Bounds, Built, Kindof, Level, turned};
use super::image_words::{are_the_shapes, keep_in_image};
use super::saved_bend::judge_route;
use super::shape_state::{ShapeRead, new_work};
use super::{
    CONNECT_ITEMS, CustomIn, FrameShows, Keep, MOST_GROUP_DEPTH, ShapeInput, beside_text, carries_geometry, clone_out, connection_rows,
    connector_geometry, count_object, custom_geometry, ellipse_geometry, extrudes, flips_ride_in_data, frame_object_label, frame_shows, glue_box,
    glue_carried_ends, glued_ends, group_place, judge_tier2, keep_attributes, keep_children, keep_field_markup, keep_glue_held, keep_markup_places,
    line_geometry, mark_object, mark_text_object, member_positions, outline_boxed, own_glue, parse_transform, picture, points_reversed,
    poly_geometry, put, put_back_markup, put_default_label_angle, put_face_words, put_group_entry, put_member_formulas, read_2d, read_line,
    reconcile_route, rectangle, regular_polygon_geometry, replacement, replacement_image, rounding, rows_for_ends, rows_of_text, shell_markers,
    shows_text, stale_sizes, style_group_frame, style_mirrors_of_picture, turn_text, units_of, with_name,
};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::kept::held;
use crate::read::styling::sheets;
use crate::read::styling::styles::Family;
use crate::read::values::cells;
use crate::read::values::names::Ns;
use crate::read::values::units;

/// Reads one shape element: the shape, its `draw:z-index` and its box.
pub(super) fn read_shape<'t>(r: &mut Reader, input: ShapeInput<'_, '_, '_, 't>) -> Result<Built, OdgError> {
    let mut state = shape_head(r, input)?;
    frame_and_ends(r, &mut state)?;
    group_members(r, &mut state)?;
    geometry_by_kind(r, &mut state)?;
    glue_rows(r, &mut state)?;
    text_container(r, &mut state)?;
    kept_and_attributes(r, &mut state)?;
    tier2_overlay(r, &mut state)?;
    finish_shape(r, state)
}

/// Kind, object, `take_shape`, the names, `z`, the styles and the layer.
fn shape_head<'a, 'c, 's, 't>(r: &mut Reader, input: ShapeInput<'a, 'c, 's, 't>) -> Result<ShapeRead<'a, 'c, 's, 't>, OdgError> {
    let ShapeInput { names, cx, el, kind, pcx, sc, numbered: (ordinal, id, copy, bound) } = input;
    let shows = match kind {
        Kindof::Frame => Some(frame_shows(r, &mut *names, cx, el)),
        _ => None,
    };
    // An object DiaCraft does not draw is a `Foreign` shape on its frame, counted by kind.
    let object: Option<&'static str> = match (kind, shows) {
        (Kindof::Object(word), _) => Some(word),
        (Kindof::Frame, Some(FrameShows::Object)) => Some("frame_object"),
        _ => None,
    };
    // What a frame's object is called, for the placeholder it gets when it has no picture: found here, before any child's namespaces are in scope.
    let frame_label = (object == Some("frame_object")).then(|| frame_object_label(&mut *names, el));
    count_object(r, kind, object);
    r.take_shape()?;
    let mut attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    // The element's own markup that no field reads is the `.odg`'s, and goes in the shape's `odf` slot at the end, never in the VSDX `raw` and `passthrough`.
    let odf_kept = Kept::default();
    // The automatic style the shape named, as written (the shape's own slot holds the name).
    let style_name = held::named(r, cx.shared, &attrs, Ns::Draw, "style-name")?;
    if let Some(name) = attrs.take(Ns::Draw, "name") {
        r.take_bytes(name.len().saturating_mul(2))?;
        shape.name = Some(Arc::from(name));
        shape.name_u = Some(Arc::from(name));
    }
    let z = attrs.take(Ns::Draw, "z-index").and_then(units::integer);
    // Styles.
    let graphic = attrs.take(Ns::Draw, "style-name").and_then(|n| cx.set.find(r, Family::Graphic, n, cx.file));
    let paragraph = attrs.peek(Ns::Draw, "text-style-name").and_then(|n| cx.set.find(r, Family::Paragraph, n, cx.file));
    let style = super::shape_style(r, &mut *cx, graphic, paragraph, !copy)?;
    let mut sheet = Sheet { links: style.links, ..Sheet::default() };
    // Layer.
    if let Some(layer) = attrs.peek(Ns::Draw, "layer")
        && let Some(at) = {
            r.report.work.name_lookups = r.report.work.name_lookups.saturating_add(1);
            pcx.layers.get(layer).copied()
        }
    {
        attrs.take(Ns::Draw, "layer");
        put(r, &mut sheet, "LayerMember", cells::text(&at.to_string()))?;
    }
    Ok(ShapeRead {
        names,
        cx,
        el,
        kind,
        pcx,
        sc,
        ordinal,
        id,
        copy,
        bound,
        shows,
        object,
        frame_label,
        attrs,
        shape,
        odf_kept,
        style_name,
        z,
        graphic,
        style,
        sheet,
        work: new_work(),
    })
}

/// The transform, the glued ends and the 1-D or 2-D frame.
fn frame_and_ends(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let transform = match state.attrs.peek(Ns::Draw, "transform") {
        None => None,
        Some(_) if state.kind == Kindof::Group => None,
        Some(text) => match parse_transform(r, text) {
            Some(t) => {
                state.attrs.take(Ns::Draw, "transform");
                Some(t)
            }
            None => {
                r.warn("transform_unreadable", || "a shape's draw:transform cannot be read; the shape reads as if it had none".to_owned());
                None
            }
        },
    };
    state.work.transform = transform;
    // The frame, and what is glued at each end of a connector.
    let ends = glued_ends(r, &mut state.attrs, (state.kind, state.el), &*state.sc);
    state.work.ends = ends;
    let one_d = matches!(state.kind, Kindof::Line | Kindof::Connector | Kindof::Object("measure"));
    state.work.one_d = one_d;
    let reversed = !state.copy && points_reversed(r, &*state.cx, state.kind, &state.attrs)?;
    let (w, h, bounds) = if state.kind == Kindof::Group {
        (0.0, 0.0, Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 })
    } else if one_d {
        let (w, h, bounds, l) = read_line(r, &mut state.attrs, &mut state.sheet, state.work.transform.as_ref(), state.pcx.height, ends, reversed)?;
        state.work.line = Some(l);
        (w, h, bounds)
    } else {
        let (w, h, bounds, shear) = read_2d(r, &mut state.attrs, &mut state.sheet, state.kind, state.work.transform.as_ref(), &*state.pcx)?;
        state.work.sheared = shear;
        (w, h, bounds)
    };
    state.work.w = w;
    state.work.h = h;
    state.work.bounds = bounds;
    Ok(())
}

/// The group members and the group's place.
fn group_members(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // A group's frame is the box of its members: they are read first, and then measured in it.
    if state.kind == Kindof::Group {
        if state.sc.depth >= MOST_GROUP_DEPTH {
            return Err(OdgError::TooComplex { what: "groups nested", max: MOST_GROUP_DEPTH as u64 });
        }
        state.sc.depth += 1;
        let parent = state.sc.group_ordinal.replace(state.ordinal);
        let level = super::super::read_level(r, &mut *state.names, &mut *state.cx, state.el, &mut *state.pcx, &mut *state.sc, false);
        state.sc.group_ordinal = parent;
        state.sc.depth -= 1;
        let Level { shapes, passthrough, face } = level?;
        state.odf_kept.kept = passthrough;
        state.work.members = shapes;
        // The frame of the group on the page: turned or flipped, or the box of its members, which the frame DiaCraft's document file keeps or the group's own
        // face may replace.
        let styled = style_group_frame(r, &*state.cx, state.graphic);
        let placed = group_place(
            r,
            (&state.pcx.groups, state.bound, &state.shape, styled),
            (&mut state.sheet, &mut state.work.members, &mut state.sc.index, state.ordinal),
            face,
        )?;
        state.work.w = placed.0;
        state.work.h = placed.1;
        state.work.bounds = placed.2;
        state.work.group_words = placed.3;
        state.work.corners = placed.4;
        // The group's own angle, which the group round it takes away again if it is turned, and puts back.
        let entry = state.bound.get(&state.pcx.groups, state.shape.name_u.as_deref().unwrap_or_default());
        state.work.own_turn = entry.and_then(|entry| entry.frame).or(styled).and_then(|kept| kept.own_turn);
        if let Some(turn) = state.work.own_turn {
            turned::put_own_turn(r, &mut state.sheet, turn)?;
        }
        for member in &mut state.work.members {
            if let Some(turn) = member.own_turn.take() {
                turned::put_own_turn(r, Arc::make_mut(&mut member.shape.sheet), turn)?;
            }
            if let Some(place) = member.line_place.take() {
                place.restore(Arc::make_mut(&mut member.shape.sheet));
            }
        }
        put_member_formulas(r, &mut state.work.members)?;
        state.shape.kind = ShapeType::Group;
    }
    style_mirrors_of_picture(r, &*state.cx, &mut state.sheet, (state.shows.as_ref(), state.graphic))?;
    Ok(())
}

/// The geometry by kind.
fn geometry_by_kind(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let u = units_of(&state.sheet);
    state.work.u = u;
    let mut extra_glue: Vec<Arc<Row>> = Vec::new();
    let mut standard_glue = true;
    let mut has_connector_path = false;
    let mut boxed = glue_box(state.kind, state.attrs.peek(Ns::Draw, "kind"));
    let mut text_turn = None;
    match state.kind {
        Kindof::Rect => {
            rectangle(r, &mut *state.cx, &mut state.sheet)?;
            rounding(r, &mut state.attrs, &mut state.sheet)?;
        }
        Kindof::Ellipse | Kindof::Circle => ellipse_geometry(r, &mut state.attrs, &mut state.sheet, state.kind, (state.work.w, state.work.h), u)?,
        Kindof::Line => line_geometry(r, &mut state.sheet, state.work.w, u)?,
        Kindof::Polyline | Kindof::Polygon | Kindof::Path => {
            let sections = poly_geometry(r, &mut state.attrs, state.kind, &mut *state.pcx, (state.work.w, state.work.h))?;
            boxed = outline_boxed(&state.sheet, &sections, (state.work.w, state.work.h)).unwrap_or(boxed);
            super::super::geometry_sections(r, sections, state.work.w, state.work.h, &mut state.sheet)?;
        }
        Kindof::RegularPolygon => regular_polygon_geometry(r, &mut state.attrs, &mut state.sheet, &mut *state.pcx, (state.work.w, state.work.h))?,
        // A text frame has the rectangle, so that its style's fill and line draw.
        Kindof::Frame if matches!(state.shows, Some(FrameShows::Text(_))) => rectangle(r, &mut *state.cx, &mut state.sheet)?,
        Kindof::Custom => {
            let made = custom_geometry(
                r,
                CustomIn {
                    names: &mut *state.names,
                    cx: &mut *state.cx,
                    el: state.el,
                    sheet: &mut state.sheet,
                    size: (state.work.w, state.work.h, u),
                    pcx: &mut *state.pcx,
                    style: &state.style,
                },
            )?;
            state.object = state.object.or(made.object);
            extra_glue = made.glue;
            standard_glue = made.standard_glue;
            // An object the reader does not draw (a fontwork) keeps its text as the file has it.
            text_turn = made.object.is_none().then_some(made.text_turn);
        }
        Kindof::Connector => {
            if let Some(line) = state.work.line {
                has_connector_path = connector_geometry(r, &mut state.attrs, &mut state.sheet, &line, &mut *state.pcx, state.work.w, u)?;
            }
            for (which, glue) in [(connectors::Which::Begin, state.work.ends[0]), (connectors::Which::End, state.work.ends[1])] {
                if let Some(glue) = glue {
                    // A `Connect` row: its fields and the two names it holds.
                    r.take_items(CONNECT_ITEMS)?;
                    state.sc.connects.push(connectors::connect(state.id, which, glue));
                }
            }
        }
        Kindof::Frame | Kindof::Group | Kindof::Object(_) => {}
    }
    state.work.extra_glue = extra_glue;
    state.work.standard_glue = standard_glue;
    state.work.has_connector_path = has_connector_path;
    state.work.boxed = boxed;
    state.work.text_turn = text_turn;
    Ok(())
}

/// The glue rows and the style's local cells.
fn glue_rows(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let place = turn_text(r, &mut state.sheet, state.kind, state.work.text_turn, state.work.boxed)?;
    state.work.place = place;
    let corners = state.work.corners.take();
    state.work.corners = turned::corners_of(state.kind, corners, &state.sheet, state.work.line);
    // The four standard connection rows, shared by shapes of one size, and the glue points a shape lists.
    let element_glue =
        connectors::glue_points(r, &mut *state.names, state.el, (state.work.w, state.work.h), state.work.u, state.work.extra_glue.len(), place)?;
    state.work.extra_glue.extend(element_glue);
    let (standard_glue, extra_glue) =
        own_glue(&*state.cx, (state.kind, state.copy, state.graphic), state.work.standard_glue, std::mem::take(&mut state.work.extra_glue));
    state.work.standard_glue = standard_glue;
    state.work.extra_glue = extra_glue;
    state.work.extra_glue.extend(rows_for_ends(r, &*state.sc, state.el, state.work.line.as_ref(), state.pcx.height)?);
    connection_rows(
        r,
        &mut *state.cx,
        &mut state.sheet,
        (state.work.w, state.work.h, state.work.u),
        (state.work.standard_glue, place),
        std::mem::take(&mut state.work.extra_glue),
    )?;
    // The style's local cells.
    sheets::apply(r, &mut state.sheet, clone_out(&state.style.local))?;
    Ok(())
}

/// The text box, picture or object container and the text.
fn text_container(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // Text, pictures, and the children kept.
    // A frame's text box or picture is read within its own namespace declarations.
    let mut shown_image = None;
    // What each paragraph of the shape's text named; the text's `.odg` data is made at the end, from the rows as they are then.
    let mut text_paragraphs: Vec<text::ParaOdf> = Vec::new();
    let mut bare_text = false;
    let (container, inner) = match state.shows {
        Some(FrameShows::Text(text_box)) => {
            let mark = state.names.enter(text_box);
            (Some(text_box), mark)
        }
        Some(FrameShows::Image(image)) => {
            let mark = state.names.enter(image);
            state.shape.kind = ShapeType::Foreign;
            let mut foreign = picture(r, &mut *state.names, &mut *state.cx, image)?;
            // The words in the image are the shape's own where the frame's data says so, a copy's too, and another program's markup elsewhere.
            let own_words = state.graphic.and_then(|g| state.cx.set.get(g)).is_some_and(|s| !s.common && are_the_shapes(&s.dia.tier2));
            keep_in_image(r, &mut *state.names, image, &mut foreign, own_words)?;
            replacement(r, &mut *state.names, &mut *state.cx, state.el, image, &foreign)?;
            state.shape.foreign = Some(Arc::new(foreign));
            (own_words.then_some(image), mark)
        }
        // An object frame shows its replacement image, the first `draw:image` it holds, when it has one.
        Some(FrameShows::Object) => {
            state.shape.kind = ShapeType::Foreign;
            let mut mark = 0;
            if let Some(image) = replacement_image(&mut *state.names, state.el) {
                mark = state.names.enter(image);
                let mut foreign = picture(r, &mut *state.names, &mut *state.cx, image)?;
                keep_in_image(r, &mut *state.names, image, &mut foreign, false)?;
                state.shape.foreign = Some(Arc::new(foreign));
                shown_image = Some(image);
            }
            (None, mark)
        }
        None => (if state.kind == Kindof::Group || state.object.is_some() { None } else { Some(state.el) }, 0),
    };
    if state.object.is_some() && state.shape.kind != ShapeType::Foreign {
        state.shape.kind = ShapeType::Foreign;
    }
    mark_object(r, &mut state.sheet, &state.shape, state.object, state.frame_label)?;
    if let Some(container) = container {
        let t = text::read(r, &mut *state.names, &mut *state.cx, container, &state.style.text_layers, state.style.text_size)?;
        let in_image = matches!(state.shows, Some(FrameShows::Image(_)));
        state.work.empty_text = t.text.is_none();
        // An empty paragraph in an image is LibreOffice's, which writes one in each.
        bare_text = !in_image && state.work.empty_text && beside_text::holds_bare_paragraph(&mut *state.names, container);
        if in_image {
            state.work.beside_text = beside_text::keep_lists(r, &mut *state.names, &t)?;
        } else if shows_text(state.shows.as_ref()) {
            state.work.beside_text = beside_text::keep_box(r, &mut *state.names, container, &t, &mut state.odf_kept.kept)?;
        } else {
            (state.work.beside_text, state.work.among_text) = beside_text::keep_among(r, &mut *state.names, &t)?;
        }
        rows_of_text(&mut state.sheet, &t)?;
        state.shape.text = t.text.map(Arc::new);
        text_paragraphs = t.odf;
        mark_text_object(r, &mut state.sheet, t.holds_object)?;
    }
    state.names.leave(inner);
    state.work.shown_image = shown_image;
    state.work.text_paragraphs = text_paragraphs;
    state.work.bare_text = bare_text;
    Ok(())
}

/// The label angle, the kept children, the alt text and the attributes.
fn kept_and_attributes(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // The default is for a connector whose style carries no data of DiaCraft's (a drawing of another program, or a shape DiaCraft gave none): where it carries some, the data is the
    // shape as DiaCraft had it, a text that turns with its line included (a one-dimensional master with no `TxtAngle`), and the overlay below gives it. A save of a connector the
    // default turned carries its `TxtAngle`, so the label stays level once the style holds data.
    let carries_data = !state.copy && state.graphic.and_then(|g| state.cx.set.get(g)).is_some_and(|s| !s.common && !s.dia.tier2.is_empty());
    put_default_label_angle(
        r,
        &mut state.sheet,
        carries_data,
        (state.kind, state.sc.depth, state.work.transform.is_some(), state.shape.text.is_some()),
        state.work.place.angle,
    )?;
    // Children of the element that are not text: kept, in place.
    let keep = match (state.kind, state.shows) {
        (Kindof::Frame, Some(FrameShows::Object)) => Keep::AllBut(state.work.shown_image),
        (Kindof::Frame, _) => Keep::AllBut(state.shows.and_then(FrameShows::child)),
        _ if state.object.is_some() => Keep::AllBut(None),
        (Kindof::Group, _) => Keep::Members,
        _ => Keep::NotText { empty: state.work.empty_text },
    };
    // The title and the description are rows of the `User` section, and the elements that became rows are not kept.
    let alt = alt::find(&mut *state.names, state.el);
    alt.put(r, &mut state.sheet)?;
    keep_children(r, &mut *state.names, state.el, &mut state.odf_kept.kept, keep, &alt, &state.work.among_text)?;
    state.work.alt = alt;
    // Attributes not mapped: kept as the file has them (`keep_attributes`).
    state.odf_kept.raw = keep_attributes(r, &*state.names, &state.attrs, state.cx.legacy)?;
    Ok(())
}

/// What the document file says of a group, put on it: its words taken away, its cells and links, and the ends that are glued.
fn overlay_of_entry(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let held = if state.kind == Kindof::Group { state.bound.get(&state.pcx.groups, state.shape.name_u.as_deref().unwrap_or_default()) } else { None };
    if held.is_some_and(|entry| entry.no_words) {
        // The words of its master that the group took away: the words another program gave the group are put over this below.
        state.shape.text = Some(Arc::default());
    }
    let entry = put_group_entry(
        r,
        &mut *state.pcx,
        (state.kind, state.bound),
        &mut state.shape,
        &mut state.sheet,
        (&state.work.members, state.sc.depth == 0),
    )?;
    state.work.frame_formulas = entry.formulas;
    state.work.group_ends = entry.ends.map(Box::new);
    state.work.entry_markers = entry.markers;
    for end in entry.glue {
        r.take_items(CONNECT_ITEMS)?;
        state.sc.glued.push(end.connect(state.shape.id));
    }
    Ok(())
}

/// The tier 2 overlay and the tier 3 judgement.
fn tier2_overlay(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // Tier 2: what the shape's own automatic style carries over what its native markup gave. A copy is read without it;
    // a group's own style carries none.
    overlay_of_entry(r, state)?;
    // The markers the `vsdx` shell of a shape written as one element holds.
    let mut own_markers: Vec<Arc<Shape>> = Vec::new();
    put_face_words(r, &mut state.shape, &mut state.sheet, state.work.group_words.take())?;
    let (mut stale, mut stale_link, mut natives) = (Vec::new(), None, None);
    let mut carried = turned::Carried::default();
    // The outline DiaCraft's data carried: the cells' outline is then not the element's, and no value of the element's outline is held beside them.
    let mut geometry_carried = false;
    // Whether DiaCraft's data carried the rows of a gradient: the cells are then the model's own, and no value of a gradient of DiaCraft's own is held beside them.
    let mut gradient_carried = false;
    // What a custom shape's markup says of an extrusion, and what is to be read of it.
    let mut extruded = None;
    if !state.copy && state.kind != Kindof::Group {
        let set = state.cx.set;
        if let Some(dia) = state.graphic.and_then(|g| set.get(g)).filter(|s| !s.common && !s.dia.tier2.is_empty()) {
            let mut tier2 = crate::ext::payload::decode(r, &dia.dia.tier2)?;
            put_back_markup(&mut tier2, &mut state.odf_kept);
            state.work.positions = member_positions(r, &*state.sc, dia, &tier2, (state.id, state.ordinal), state.work.bounds, state.work.line)?;
            state.work.line_place = tier2.line_place.take().filter(|_| state.sc.depth > 0 && state.work.one_d);
            // A member's carried place and size are measured as the markup's are, before what tier 3 judges of them. A segment written as an outline has no end in
            // its markup: its data says its places on the page, and the group measures them with the rest.
            let outlined = matches!(state.kind, Kindof::Polyline | Kindof::Path) && crate::ext::tier3::carries_segment(&tier2);
            let member = state.sc.depth > 0 && !outlined;
            let said = tier2.cells.get("Angle").and_then(|c| c.value.clone());
            let resized = keep_markup_places((member, flips_ride_in_data(state.kind, state.shows)), &state.sheet, &mut tier2);
            let angle_stands = tier2.cells.get("Angle").is_some_and(|c| c.value == said);
            // A connector's rows are judged by the path of the file, before tier 3 judges the rest (its element has no outline kind).
            let words = state.shape.text.is_some() || tier2.text.is_some();
            let d = state.names.attrs(state.el).peek(Ns::Svg, "d");
            let mut routed_anew = judge_route(r, (state.kind == Kindof::Connector, d, state.sc.depth == 0, words), &mut state.sheet, &mut tier2)?;
            // Tier 3: an item whose native outputs changed since DiaCraft wrote it (LibreOffice edited the path, the text, the name or a line end) is left out, and what
            // the markup says stands.
            (stale, stale_link, natives) =
                judge_tier2(r, &mut *state.names, state.el, state.kind, (&state.shape, &state.sheet, &state.style.local.other_ends), &mut tier2)?;
            stale.append(&mut routed_anew);
            stale_sizes(r, resized, &mut stale)?;
            if tier2.text_end {
                text::last_break::put_back(r, &mut state.shape)?;
            }
            // The same for what the data says of the extrusion, which is judged part by part.
            extruded = extrudes(state.kind, state.object)
                .then(|| extrude::judge_data(r, &mut *state.names, (set, state.el, state.graphic), &mut tier2, (&mut stale, &mut natives)))
                .transpose()?;
            reconcile_route(r, (state.work.has_connector_path, state.sc.depth == 0, words), &mut state.sheet, &mut tier2)?;
            geometry_carried = carries_geometry(&tier2);
            gradient_carried = tier2.sections.iter().any(|s| s.name.as_str() == "FillGradient");
            carried = turned::Carried { angle_stands, ..turned::Carried::of(&tier2, geometry_carried) };
            keep_field_markup(r, state.cx, &state.sheet, state.shape.text.as_deref(), tier2.text.as_mut(), &mut state.work.text_paragraphs)?;
            // The glue points the markup gave, whose rows a carried `Connection` section replaces: a row of it that is still what its element gives has the element held again.
            let glue =
                if tier2.sections.iter().any(|s| s.name.as_str() == "Connection") { connectors::markup_glue_rows(&state.sheet) } else { Vec::new() };
            // The glue DiaCraft's data carries: a `Connect` row of the page for each end the markup cannot glue, kept for the page to take once it is numbered.
            let mut carried_glue = std::mem::take(&mut tier2.connects);
            // An end glued to a connector is written free and its glue is carried: it holds only while the markup puts the end where the carried cells do. An end another program
            // moved is free at the markup's place, and the carried formula is not taken (the cells win over carried data).
            keep_glue_held(&mut tier2, &state.sheet, &mut carried_glue);
            own_markers = shell_markers(r, tier2.vsdx.as_deref(), state.sc.depth)?;
            crate::ext::payload::apply(tier2, &mut state.shape, &mut state.sheet)?;
            if !carried_glue.is_empty() {
                let modelled = state.sc.modelled_ids();
                glue_carried_ends(r, &mut state.sheet, &carried_glue, modelled);
            }
            for end in carried_glue {
                r.take_items(CONNECT_ITEMS)?;
                state.sc.glued.push(end.connect(state.shape.id));
            }
            connectors::restore_held_glue(r, &mut state.sheet, &glue)?;
            state.work.carries_tier2 = true;
        }
    }
    state.work.own_markers = own_markers;
    state.work.stale = stale;
    state.work.stale_link = stale_link;
    state.work.natives = natives;
    state.work.carried = carried;
    state.work.geometry_carried = geometry_carried;
    state.work.gradient_carried = gradient_carried;
    state.work.extruded = extruded;
    Ok(())
}

/// The extrusion, the held data, the children and the markers.
fn finish_shape(r: &mut Reader, mut state: ShapeRead<'_, '_, '_, '_>) -> Result<Built, OdgError> {
    // The effect cells of an extrusion the markup says: of a shape with no data of DiaCraft's all of them, of one with some what another program changed.
    let record = extrudes(state.kind, state.object)
        .then(|| extrude::read_into(r, &mut *state.names, (state.cx.set, state.el, state.graphic), state.work.extruded.take(), &mut state.sheet))
        .transpose()?
        .flatten();
    if state.work.carries_tier2 {
        // The elements are what another program edits, and DiaCraft's data may have been kept through an edit: where a carried row says another text, the element's stands.
        let given = state.work.alt.reconcile(r, &mut state.sheet)?;
        let link = (state.shape.master, state.shape.master_shape);
        state.work.given_alt = (!given.is_empty() && link != (None, None)).then_some((link, given));
    }
    let natives = with_name(state.kind, &state.shape, state.work.natives.take());
    // The `.odg` data of the shape: what no field reads, the style it named, the values its styles and its element hold beside their stand-in cells, with the stamps of the cells as
    // read (after tier 2), the units no cell spells and the paragraphs of its text.
    let facts = held::Facts {
        kind: state.kind,
        el: state.el,
        attrs: &state.attrs,
        graphic: state.graphic,
        transform: state.work.transform.is_some(),
        one_d: state.work.one_d,
        style_name: state.style_name.take(),
        kept: state.odf_kept,
        paragraphs: state.work.text_paragraphs,
        frame_text: shows_text(state.shows.as_ref()),
        bare_text: state.work.bare_text,
        geometry_carried: state.work.geometry_carried,
        gradient_carried: state.work.gradient_carried,
        record,
    };
    let set = state.cx.set;
    let shared = &mut *state.cx.shared;
    held::shape_data(r, &mut *state.names, set, shared, &mut state.shape, &state.sheet, facts)?;
    beside_text::put_on_text(&mut state.shape, state.work.beside_text);
    state.shape.sheet = Arc::new(state.sheet);
    // The members, with the markers of the group's entry put back at their places (R28 item 4), or the markers of a shape written as one element.
    let mut children: Vec<Arc<Shape>> = state.work.members.into_iter().map(|b| Arc::new(b.shape)).collect();
    crate::delmarkers::put_back(
        &mut children,
        state.work.entry_markers.into_iter().filter(|(_, m)| crate::delmarkers::fits(m, state.sc.depth.saturating_add(1))).collect(),
    );
    children.extend(state.work.own_markers);
    state.shape.children = diacraft_doc::SharedVec::from_vec(children);
    Ok(Built {
        shape: state.shape,
        z: state.z,
        bounds: state.work.bounds,
        tier2: state.work.carries_tier2,
        given_alt: state.work.given_alt,
        positions: state.work.positions,
        corners: state.work.corners,
        carried: state.work.carried,
        line_place: state.work.line_place,
        own_turn: state.work.own_turn,
        sheared: state.work.sheared,
        stale: state.work.stale,
        stale_link: state.work.stale_link,
        natives,
        frame_formulas: state.work.frame_formulas,
        ends: state.work.group_ends,
    })
}
