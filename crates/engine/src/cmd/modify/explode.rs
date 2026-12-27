use snipecad_geom::{Ellipse as GEllipse, Mat3};

use super::{Entity, EntityKind, Handle, PolyVertex, Polyline, Result, Segment, Session, Value, Vec2, arc_at, json, line, lwpoly, targets, v3};

// ---------------- explode / array / order / break / join ----------------

/// `ell` placed by `m` as an ELLIPSE at elevation `z`; `None` when `m` flattens it.
fn placed_ellipse(ell: GEllipse, m: &Mat3, z: f64) -> Option<EntityKind> {
    let g = ell.transformed(m);
    let len = g.major.len();
    (len.is_finite() && len > 0.0 && g.ratio.is_finite() && g.ratio > 0.0).then(|| {
        EntityKind::Ellipse(snipecad_doc::Ellipse { center: g.center.to3(z), major: g.major.to3(0.0), ratio: g.ratio, start: g.start, end: g.end })
    })
}

/// The pieces of block object `be` placed by `m`, a transform that stretches unevenly (a block
/// reference whose X and Y scales differ), where its own kind can't hold the result: a circle
/// or an arc becomes an ellipse or an elliptical arc, a polyline with arc segments (and no
/// widths) its lines and elliptical arcs. `None`: the object transforms as itself.
fn stretched_pieces(be: &Entity, m: &Mat3) -> Option<Vec<Entity>> {
    let circular = |center: Vec2, radius: f64, start: f64, end: f64| GEllipse { center, major: Vec2::X * radius, ratio: 1.0, start, end };
    let kinds = match &be.kind {
        EntityKind::Circle(c) => vec![placed_ellipse(GEllipse::full(c.center.xy(), Vec2::X * c.radius, 1.0), m, c.center.z)?],
        EntityKind::Arc(a) => vec![placed_ellipse(circular(a.center.xy(), a.radius, a.start, a.end), m, a.center.z)?],
        EntityKind::Ellipse(el) => {
            let g = GEllipse { center: el.center.xy(), major: el.major.xy(), ratio: el.ratio, start: el.start, end: el.end };
            vec![placed_ellipse(g, m, el.center.z)?]
        }
        EntityKind::LwPolyline(p)
            if p.vertices.iter().any(|v| v.bulge != 0.0)
                && p.const_width == 0.0
                && p.vertices.iter().all(|v| v.start_width == 0.0 && v.end_width == 0.0) =>
        {
            // The pieces hold world heights; a polyline facing down has its elevation along -Z.
            let z = if crate::cmd::curves::faces_down(be) { -p.elevation } else { p.elevation };
            let pl = Polyline { vertices: p.vertices.clone(), closed: p.closed };
            pl.segments()
                .into_iter()
                .map(|s| match s {
                    Segment::Line(l) => Some(EntityKind::Line(snipecad_doc::Line { a: m.apply(l.a).to3(z), b: m.apply(l.b).to3(z) })),
                    Segment::Arc { arc: a, .. } => placed_ellipse(circular(a.center, a.radius, a.start, a.end), m, z),
                })
                .collect::<Option<Vec<_>>>()?
        }
        _ => return None,
    };
    // The pieces of a polyline are new objects, as when it explodes itself: its xdata goes, and no
    // piece stands for it. An ellipse does stand for its circle or arc: links to that follow.
    let (mut handle, mut common) = (be.handle, be.common.clone());
    if matches!(be.kind, EntityKind::LwPolyline(_)) {
        handle = Handle(0);
        common.xdata.clear();
    }
    Some(kinds.into_iter().map(|kind| Entity { handle, common: common.clone(), kind }).collect())
}

fn explode_block_ref(d: &snipecad_doc::Drawing, e: &Entity, ins: &snipecad_doc::Insert) -> Option<Vec<Entity>> {
    if let Some(items) = crate::cmd::array::explode_array(d, e) {
        return Some(items);
    }
}

/// [`place_in_z`] with the reference's height already worked out: `base_z`, the Z of the block's
/// base point, lands at `at`, and heights from there are times `f`.
pub(crate) fn place_at((at, f): (f64, f64), base_z: f64, from: &EntityKind, piece: &mut Entity) {
    // The elevation of a polyline or hatch runs along its normal: for one facing down it is the
    // height's negative, so the heights it is placed by are negated too.
    let down = piece.common.extrusion.z < 0.0 && matches!(piece.kind, EntityKind::LwPolyline(_) | EntityKind::Hatch(_));
    let up = if down { -1.0 } else { 1.0 };
    piece.kind.place_heights(up * base_z, f, up * at);
    piece.common.thickness *= f;
    // Sizes along Z, which the plan transform scaled by the X and Y scale.
    match (from, &mut piece.kind) {
        (EntityKind::Helix(h), EntityKind::Helix(p)) => p.height = h.height * f,
        (EntityKind::Insert(i), EntityKind::Insert(p)) => p.scale.z = i.scale.z * f,
        (EntityKind::MLeader(m), EntityKind::MLeader(p)) => {
            if let (Some(b), Some(pb)) = (&m.block, &mut p.block) {
                pb.scale.z = b.scale.z * f;
            }
        }
        _ => {}
    }
}

/// The blocks [`keep_skewed`] made, by what they hold: the block it is from, whether the reference
/// was in plan (an array's items have their heights only then), and the objects' places in it.
pub(crate) type SkewedBlocks = HashMap<(String, bool, std::ops::Range<usize>), String>;

/// Whether `m` skews block object `be`, a nested block reference: it stretches it at an angle to its
/// axes, which no block reference can hold.
fn is_skewed(be: &Entity, m: &Mat3) -> bool {
    matches!(&be.kind, EntityKind::Insert(i) if m.similarity_scale().is_none() && i.stretched(m).is_none())
}

/// What EXPLODE takes from the block `blk` of reference `e`, in the block's coordinates: its
/// objects, or those of an associative array's items.
fn block_objects<'a>(d: &cadcraft_doc::Drawing, e: &Entity, blk: &'a cadcraft_doc::Block) -> Vec<Cow<'a, Entity>> {
    match crate::cmd::array::array_objects(d, e) {
        Some(items) => items.into_iter().map(Cow::Owned).collect(),
        None => blk.entities.iter().map(|be| Cow::Borrowed(&**be)).collect(),
    }
}

/// Whether reference `e` draws nothing but references that it skews.
fn only_skewed(d: &cadcraft_doc::Drawing, e: &Entity) -> bool {
    let EntityKind::Insert(ins) = &e.kind else { return false };
    let Some(blk) = d.block(&ins.block) else { return false };
    let m = ins.transform(blk.base.xy());
    if minserted(ins) || m.similarity_scale().is_some() {
        return false;
    }
    let objects = block_objects(d, e, blk);
    !objects.is_empty() && objects.iter().all(|be| is_skewed(be, &m))
}

/// Give the references that EXPLODE leaves of `exploded` among its `parts` (see
/// [`explode_block_ref`]) blocks of their own, each holding a run of the nested references that
/// `exploded` skews. `made` has the blocks made so far, for references to one block to share.
/// Returns whether there was such a reference.
pub(crate) fn keep_skewed(d: &mut cadcraft_doc::Drawing, exploded: Handle, parts: &mut [Entity], made: &mut SkewedBlocks) -> bool {
    let mut left = parts.iter_mut().filter(|p| p.handle == exploded).peekable();
    let Some(first) = left.peek() else { return false };
    let EntityKind::Insert(ins) = &first.kind else { return false };
    let Some(from) = d.block(&ins.block).cloned() else { return false };
    let m = ins.transform(from.base.xy());
    let in_plan = crate::snap::plan_z(&first.common, ins, (0.0, 1.0)).is_some();
    let objects = block_objects(d, first, &from);
    let mut at = 0;
    let mut number = 1;
    for (i, rest) in left.enumerate() {
        let start = at + objects.iter().skip(at).take_while(|be| !is_skewed(be, &m)).count();
        at = start + objects.iter().skip(start).take_while(|be| is_skewed(be, &m)).count();
        let EntityKind::Insert(ins) = &mut rest.kind else { continue };
        let key = (ins.block.to_lowercase(), in_plan, start..at);
        ins.block = if let Some(name) = made.get(&key) {
            name.clone()
        } else {
            let name = loop {
                let name = format!("*E{number}");
                number += 1;
                if d.block(&name).is_none() {
                    break name;
                }
            };
            let mut held: Vec<Entity> = objects.iter().take(at).skip(start).map(|be| (**be).clone()).collect();
            let mut blk = cadcraft_doc::Block { base: from.base, units: from.units, ..cadcraft_doc::Block::new(&name) };
            crate::cmd::blocks::renumber(d, &mut held);
            held.into_iter().for_each(|e| blk.entities.push(e));
            d.blocks.insert(name.clone(), std::sync::Arc::new(blk));
            made.insert(key, name.clone());
            name
        };
        // One piece has the handle of the reference; the others stand for no object of their own.
        if i > 0 {
            rest.handle = Handle(0);
        }
    }
    true
}

/// The pieces of a block reference. The nested references it skews can't be pieces of their own:
/// one piece stands for each run of them (what is drawn between two runs can hide the first and be
/// hidden by the second), a copy of the reference with its handle, which [`keep_skewed`] gives a
/// block with only them. `None` when there would be no other piece.
fn explode_block_ref(d: &cadcraft_doc::Drawing, e: &Entity, ins: &cadcraft_doc::Insert) -> Option<Vec<Entity>> {
    let array = d.array_params(e).is_some();
    // A MINSERT grid stays whole, as in AutoCAD 2024 (see `explode`).
    if (minserted(ins) && !array) || only_skewed(d, e) {
        return None;
    }
    let blk = d.block(&ins.block)?;
    let m = ins.transform(blk.base.xy());
    let stretched = m.similarity_scale().is_none();
    Some(
        blk.entities
            .iter()
            .flat_map(|be| {
                stretched.then(|| stretched_pieces(be, &m)).flatten().unwrap_or_else(|| {
                    let mut ne = (**be).clone();
                    ne.kind.transform(&m);
                    vec![ne]
                })
            })
            .map(|mut ne| {
                if ne.common.layer == "0" {
                    ne.common.layer = e.common.layer.clone();
                }
                if ne.common.color == snipecad_color::Color::ByBlock {
                    ne.common.color = e.common.color;
                }
                ne
            })
            .collect(),
    )
}

fn explode_mtext(e: &Entity, m: &snipecad_doc::MText) -> Vec<Entity> {
    snipecad_fonts::plain_mtext(&m.contents)
        .split('\n')
        .enumerate()
        .map(|(i, l)| {
            let at = m.insert.xy() + Vec2::from_angle(m.rotation - std::f64::consts::FRAC_PI_2) * (m.height * (1.0 + 5.0 / 3.0 * i as f64));
            Entity {
                handle: Handle(0),
                common: e.common.clone(),
                kind: EntityKind::Text(snipecad_doc::Text {
                    insert: v3(at),
                    align_pt: None,
                    height: m.height,
                    value: l.into(),
                    rotation: m.rotation,
                    width_factor: 1.0,
                    oblique: 0.0,
                    style: m.style.clone(),
                    halign: Default::default(),
                    valign: Default::default(),
                    backwards: false,
                    upside_down: false,
                }),
            }
        })
        .collect()
}

/// The entities of a boundary's lines and arcs, on the object's layer and style and at its height
/// (0 for a region, which holds none).
fn segment_entities(e: &Entity, segs: impl IntoIterator<Item = Segment>) -> Vec<Entity> {
    let (z, _) = crate::cmd::curves::end_heights(e);
    segs.into_iter()
        .map(|s| {
            let k = match s {
                Segment::Line(l) => EntityKind::Line(cadcraft_doc::Line { a: l.a.to3(z), b: l.b.to3(z) }),
                Segment::Arc { arc: a, .. } => arc_at(&a, z),
            };
            Entity { handle: Handle(0), common: e.common.clone(), kind: k }
        })
        .collect()
}

fn explode_dimension(d: &snipecad_doc::Drawing, e: &Entity, dm: &snipecad_doc::Dimension) -> Vec<Entity> {
    // The dimension as drawn: its overrides, DIMSCALE (0 = the drawing's) and text font.
    let style = d.dim_style(&dm.style).cloned().unwrap_or_default().with_overrides(&dm.overrides);
    let g = snipecad_render::dimension_in(d, dm);
    let line_entity = |l: &Vec<Vec2>| {
        if l.len() == 2 {
            Some(Entity { handle: Handle(0), common, kind: line(*l.first()?, *l.get(1)?) })
        } else {
            Some(Entity { handle: Handle(0), common, kind: lwpoly(l.iter().map(|p| PolyVertex::new(*p)).collect(), false) })
        }
    };
    // The text's marks (arc length symbol, DIMINSPECT frame) go after the text background.
    let text_marks = &g.text_marks;
    let marks = |want: bool| g.lines.iter().enumerate().filter(move |(i, _)| text_marks.contains(i) == want);
    let mut v: Vec<Entity> = marks(false).filter_map(&line_entity).collect();
    for t in &g.fills {
        if let [a, b, c] = t.as_slice() {
            v.push(Entity {
                handle: Handle(0),
                common: e.common.clone(),
                kind: EntityKind::Solid(snipecad_doc::Solid { corners: [v3(*a), v3(*b), v3(*c), v3(*c)] }),
            });
        }
    }
    // DIMTFILL 2: the text background as a SOLID in DIMTFILLCLR, over the lines and
    // arrowheads, under the text and its marks (SOLID corners go 1, 2, 4, 3).
    if style.text_fill == 2
        && let [p0, p1, p2, p3] = g.text_fill.as_slice()
    {
        let fill = style.text_fill_color;
        let color = if fill == snipecad_doc::color::Color::ByBlock { e.common.color } else { fill };
        v.push(Entity {
            handle: Handle(0),
            common: snipecad_doc::Common { color, ..e.common.clone() },
            kind: EntityKind::Solid(snipecad_doc::Solid { corners: [v3(*p0), v3(*p1), v3(*p3), v3(*p2)] }),
        });
    }
    v.extend(marks(true).filter_map(&line_entity));
    // The text, and the part after `\X` below the dimension line as an MTEXT of its own, as the
    // dimension's `*D` block has them (#4861). The text above is the geometry's MTEXT contents,
    // so it follows what that method gives; the part below is plain text, whose braces and
    // backslashes are text in its MTEXT too.
    let above = (!g.value.is_empty()).then(|| (g.mtext_contents(), g.text_pos));
    let below = g.below.iter().filter(|(t, _)| !t.is_empty()).map(|(t, at)| (cadcraft_render::DimGeometry::mtext_plain(t), *at));
    for (contents, at) in above.into_iter().chain(below) {
        v.push(Entity {
            handle: Handle(0),
            common: e.common.clone(),
            kind: EntityKind::MText(snipecad_doc::MText {
                insert: v3(g.text_pos),
                height: g.text_height,
                width: 0.0,
                attach: 5,
                rotation: g.text_angle,
                style: style.text_style.clone(),
                contents,
                line_spacing: 1.0,
                line_spacing_exact: false,
                columns: None,
                background: None,
            }),
        });
    }
    v
}

pub(crate) fn explode_kind(d: &snipecad_doc::Drawing, e: &Entity) -> Option<Vec<Entity>> {
    // An annotative object explodes into plain objects as it draws at the current annotation scale.
    if snipecad_doc::is_annotative(e) {
        let mut se = match d.anno_draw(e) {
            snipecad_doc::AnnoDraw::Scaled { factor, by } => d.anno_placed(e, factor, by),
            _ => e.clone(),
        };
        se.common.anno_scales.clear();
        se.common.anno_moves.clear();
        return explode_kind(d, &se);
    }
    match &e.kind {
        EntityKind::LwPolyline(p) => {
            let pl = Polyline { vertices: p.vertices.clone(), closed: p.closed };
            Some(segment_entities(e, pl.segments()))
        }
        EntityKind::Insert(ins) => explode_block_ref(d, e, ins),
        // A helix explodes into its spline (seen from above).
        EntityKind::Helix(h) => Some(vec![Entity { handle: Handle(0), common: e.common.clone(), kind: EntityKind::Spline(h.spline()) }]),
        EntityKind::Polyline3d(p) => Some(
            p.points
                .windows(2)
                .filter_map(|w| {
                    let kind = EntityKind::Line(snipecad_doc::Line { a: *w.first()?, b: *w.get(1)? });
                    Some(Entity { handle: Handle(0), common: e.common.clone(), kind })
                })
                .collect(),
        ),
        // A polyface mesh explodes into its 3D faces; one without any stays as it is.
        EntityKind::PolyfaceMesh(m) => {
            let faces = m.faces3d();
            (!faces.is_empty())
                .then(|| faces.into_iter().map(|f| Entity { handle: Handle(0), common: e.common.clone(), kind: EntityKind::Face3d(f) }).collect())
        }
        EntityKind::MLine(m) => Some(crate::cmd::draw2::mline::explode(e, m)),
        EntityKind::MText(m) => Some(explode_mtext(e, m)),
        // A region explodes into its boundary's lines and arcs.
        EntityKind::Region(r) => Some(segment_entities(e, r.segments())),
        EntityKind::Dimension(dm) => Some(explode_dimension(d, e, dm)),
        EntityKind::MLeader(m) => explode_mleader(e, m),
        EntityKind::Tolerance(t) => Some(crate::cmd::tolerance::explode(d, e, t)),
        // A proxy explodes into the picture its file carries, as ordinary objects (the link to the
        // application's own object is gone). Layer 0 and ByBlock in that picture are the proxy's.
        EntityKind::Unknown(u) if !u.graphics.is_empty() => Some(
            u.graphics
                .iter()
                .map(|g| {
                    let mut ne = g.clone();
                    inherit_from_reference(d, e, &mut ne, true);
                    ne
                })
                .collect(),
        ),
        _ => None,
    }
}

pub(super) fn explode(s: &mut Session, hs: &[Handle]) -> Result<Vec<Handle>> {
    // AutoCAD 2024 refuses a MINSERT grid: "The object is minserted." (Locked ones are left
    // without a word, as `explode_with` leaves them.)
    let d = s.doc()?;
    let grids = hs
        .iter()
        .filter(|h| !crate::cmd::curves::is_locked(s, **h) && d.entity(**h).is_some_and(|e| matches!(&e.kind, EntityKind::Insert(i) if minserted(i))))
        .count();
    // A multileader whose leader leaves its landing's plane is left whole, and said so.
    let spatial = hs
        .iter()
        .filter(|h| {
            !crate::cmd::curves::is_locked(s, **h) && d.entity(**h).is_some_and(|e| matches!(&e.kind, EntityKind::MLeader(m) if !mleader_is_flat(m)))
        })
        .count();
    // A curved spline leader (two or more points before the landing) becomes a polyline through
    // its curve, not a SPLINE: said so.
    let splined = hs
        .iter()
        .filter(|h| {
            !crate::cmd::curves::is_locked(s, **h)
                && d.entity(**h).is_some_and(
                    |e| matches!(&e.kind, EntityKind::MLeader(m) if m.spline && mleader_is_flat(m) && m.leaders.iter().any(|l| l.len() >= 2)),
                )
        })
        .count();
    // A reference with nothing in it but nested ones that it skews is left whole, and said so.
    let whole = hs.iter().filter(|h| !crate::cmd::curves::is_locked(s, **h) && d.entity(**h).is_some_and(|e| only_skewed(d, e))).count();
    for _ in 0..grids {
        s.echo("The object is minserted.");
    }
    for _ in 0..spatial {
        s.echo("A multileader with leader points off its landing's plane can't be exploded.");
    }
    for _ in 0..whole {
        s.echo("A block reference holding only references that its uneven scale skews can't be exploded.");
    }
    for _ in 0..splined {
        s.echo("A spline leader was exploded into a polyline that approximates its curve.");
    }
    explode_with(s, hs, explode_kind)
}

/// A block reference with more than one row or column (MINSERT).
fn minserted(i: &snipecad_doc::Insert) -> bool {
    i.rows > 1 || i.cols > 1
}

/// Replace each of `hs` (off locked layers) by the pieces `pieces` gives for it; objects it gives
/// none for are left alone. EXPLODE, and BURST with its own pieces for block references.
pub(crate) fn explode_with(
    s: &mut Session,
    hs: &[Handle],
    pieces: impl Fn(&snipecad_doc::Drawing, &Entity) -> Option<Vec<Entity>>,
) -> Result<Vec<Handle>> {
    let space = s.space();
    explode_in(s, &space, hs, pieces)
}

/// [`explode_with`] for objects of `space`, which need not be the one being edited.
fn explode_in(
    s: &mut Session,
    space: &cadcraft_doc::Space,
    hs: &[Handle],
    pieces: impl Fn(&cadcraft_doc::Drawing, &Entity) -> Option<Vec<Entity>>,
) -> Result<Vec<Handle>> {
    let mut out = Vec::new();
    let mut made = SkewedBlocks::new();
    let mut kept = 0;
    for h in hs {
        if crate::cmd::curves::is_locked(s, *h) {
            continue;
        }
        let Some(e) = s.doc()?.entity(*h).map(|e| (**e).clone()) else { continue };
        let Some(mut parts) = pieces(s.doc()?, &e) else { continue };
        // The pieces of an object are new objects: its xdata goes with it. A block reference's
        // pieces are copies of the block's objects and keep theirs.
        let own_pieces = !matches!(e.kind, EntityKind::Insert(_));
        let d = s.doc_mut()?;
        let Some(removed) = d.remove_entity(*h) else { continue };
        if own_pieces {
            parts.iter_mut().for_each(|p| p.common.xdata.clear());
        } else if keep_skewed(d, *h, &mut parts, &mut made) {
            kept += 1;
        }
        out.extend(push_pieces(d, space, parts));
        if !own_pieces && let Some(names) = s.record_names() {
            names.erased(&removed);
        }
    }
    for _ in 0..kept {
        s.echo("Nested block references that the uneven scale skews were kept together in unnamed blocks.");
    }
    s.set_selection(Vec::new());
    Ok(out)
}

/// Put `pieces`, the placed copies of a block's objects that still have those objects' handles, in
/// `space` with new handles. Dimensions, hatches and room labels follow the pieces their own
/// objects became. Returns the new handles.
pub(crate) fn push_pieces(d: &mut cadcraft_doc::Drawing, space: &cadcraft_doc::Space, mut pieces: Vec<Entity>) -> Vec<Handle> {
    let mut items = Vec::new();
    let mut rest = pieces.as_mut_slice();
    while !rest.is_empty() {
        // An associative array gives its source objects once for each item: each item has its own
        // links. A piece without a handle stands for no object of the block.
        let mut seen = HashSet::new();
        let n = rest.iter().take_while(|p| p.handle == Handle(0) || seen.insert(p.handle)).count();
        let (item, others) = rest.split_at_mut(n);
        items.push(crate::cmd::blocks::renumber(d, item));
        crate::assoc::resnap(d, item);
        rest = others;
    }
    let mut out = Vec::new();
    for mut p in pieces {
        crate::cmd::blocks::roomtag::cut(&mut p);
        out.push(p.handle);
        if let Some(st) = d.space_mut(space) {
            st.push(p);
        }
    }
    // Room labels of a file inserted exploded: its block still has their links. Each item of an
    // array follows its own copies of the outlines.
    for copies in &items {
        crate::cmd::blocks::roomtag::relink(d, copies);
    }
    out
}

pub(super) fn run_explode(s: &mut Session, p: &Value) -> Result<Value> {
    // `proxies`: every proxy of the drawing, with no objects to name.
    if p.get("proxies").and_then(Value::as_bool).unwrap_or(false) {
        return Ok(json!({ "exploded": explode_proxies(s, ProxyAs::Objects)? }));
    }
    let hs = targets(s, p)?;
    let r = explode(s, &hs)?;
    Ok(json!({ "handles": r.iter().map(|h| h.hex()).collect::<Vec<_>>() }))
}

/// What a proxy (a custom object's picture) becomes in [`explode_proxies`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProxyAs {
    /// The picture's ordinary objects, as EXPLODE makes them.
    Objects,
    /// One block reference to a block of the picture's objects, `PROXY_<handle>`: the symbol moves
    /// and copies as one object, and EXPLODE takes it apart when needed.
    Blocks,
}

/// Every proxy of the drawing that draws something (a custom object's picture), in model space and
/// in each layout, made into `how`. Returns how many there were; those on a locked layer are left
/// as they are.
pub(crate) fn explode_proxies(s: &mut Session, how: ProxyAs) -> Result<usize> {
    let d = s.doc()?;
    let spaces: Vec<cadcraft_doc::Space> =
        std::iter::once(cadcraft_doc::Space::Model).chain(d.layouts.iter().map(|l| cadcraft_doc::Space::Paper(l.name.clone()))).collect();
    let mut done = 0;
    for space in spaces {
        let hs: Vec<Handle> = s
            .doc()?
            .space(&space)
            .map(|st| st.iter().filter(|e| matches!(&e.kind, EntityKind::Unknown(u) if !u.graphics.is_empty())).map(|e| e.handle).collect())
            .unwrap_or_default();
        if hs.is_empty() {
            continue;
        }
        match how {
            ProxyAs::Objects => {
                explode_in(s, &space, &hs, explode_kind)?;
            }
            ProxyAs::Blocks => proxies_to_blocks(s, &space, &hs)?,
        }
        // A locked proxy stays: count what went.
        done += hs.iter().filter(|h| s.doc().is_ok_and(|d| d.entity(**h).is_none())).count();
    }
    Ok(done)
}

/// Replace each proxy of `hs` (off locked layers) by a reference to a new block of its picture.
/// Layer 0 and ByBlock in the picture take the reference's layer and properties: this is how this
/// implementation makes the block behave like the proxy it replaces.
fn proxies_to_blocks(s: &mut Session, space: &cadcraft_doc::Space, hs: &[Handle]) -> Result<()> {
    // Block names in lower case, built once: a drawing with many proxies must not scan every block
    // name again for each one.
    let mut taken: std::collections::HashSet<String> = s.doc()?.blocks.keys().map(|k| k.to_ascii_lowercase()).collect();
    for h in hs {
        if crate::cmd::curves::is_locked(s, *h) {
            continue;
        }
        let Some(e) = s.doc()?.entity(*h).map(|e| (**e).clone()) else { continue };
        let EntityKind::Unknown(u) = &e.kind else { continue };
        if u.graphics.is_empty() {
            continue;
        }
        let d = s.doc_mut()?;
        let mut name = format!("PROXY_{}", h.hex());
        let mut n = 1;
        while taken.contains(&name.to_ascii_lowercase()) {
            n += 1;
            name = format!("PROXY_{}_{n}", h.hex());
        }
        taken.insert(name.to_ascii_lowercase());
        let mut block = cadcraft_doc::Block::new(&name);
        block.description = format!("Picture of a {} object", u.dxf_type);
        // The grip of a reference sits on its insertion point: put it (and the block's base
        // point, so the picture does not move) at the middle of the picture, not at 0,0.
        let mut bounds = cadcraft_geom::Bounds2::EMPTY;
        for g in &u.graphics {
            bounds = bounds.union(&cadcraft_doc::entity_bounds(d, g, 0));
        }
        let anchor = bounds.center();
        block.base = v3(anchor);
        for g in &u.graphics {
            let mut ge = g.clone();
            ge.handle = d.new_handle();
            block.entities.push(ge);
        }
        d.blocks.insert(name.clone(), std::sync::Arc::new(block));
        d.remove_entity(*h);
        let mut common = e.common.clone();
        common.xdata.clear();
        let handle = d.new_handle();
        let insert = cadcraft_doc::Insert { block: name, insert: v3(anchor), ..Default::default() };
        if let Some(st) = d.space_mut(space) {
            st.push(Entity { handle, common, kind: EntityKind::Insert(insert) });
        }
    }
    s.set_selection(Vec::new());
    Ok(())
}
