//! Some legacy PDFs encode mathematical symbols as digits even in ToUnicode.
//! Only remap sparse, single-byte CFF subsets whose actual outlines confirm it.
use lopdf::{dictionary, Dictionary, Document, Object};
use ttf_parser::{cff, OutlineBuilder};

#[derive(Default)]
struct Shape {
    contours: Vec<Vec<(f32, f32)>>,
    invalid: bool,
}
impl OutlineBuilder for Shape {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.contours.len() >= 2 {
            self.invalid = true;
            return;
        }
        self.contours.push(vec![(x, y)]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        if let Some(c) = self.contours.last_mut().filter(|c| c.len() < 13) {
            c.push((x, y));
        } else {
            self.invalid = true;
        }
    }
    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
        self.invalid = true;
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        self.invalid = true;
    }
    fn close(&mut self) {}
}

fn symbol(shape: &Shape) -> Option<&'static str> {
    if shape.invalid {
        return None;
    }
    let mut bar = None;
    let mut plus = None;
    for points in &shape.contours {
        let mut p = points.clone();
        if p.first() == p.last() {
            p.pop();
        }
        if !matches!(p.len(), 4 | 12)
            || p.iter()
                .zip(p.iter().cycle().skip(1))
                .any(|(a, b)| (a.0 == b.0) == (a.1 == b.1))
        {
            return None;
        }
        let mut xs: Vec<_> = p.iter().map(|a| a.0).collect();
        let mut ys: Vec<_> = p.iter().map(|a| a.1).collect();
        xs.sort_by(f32::total_cmp);
        xs.dedup();
        ys.sort_by(f32::total_cmp);
        ys.dedup();
        match (&xs[..], &ys[..]) {
            ([x, r], [y, t]) if p.len() == 4 && r - x > 4. * (t - y) && *y > 0. => {
                bar = Some((*x, *r, *t))
            }
            ([x, l, h, r], [y, b, t, u])
                if p.len() == 12
                    && h - l < (r - x) / 3.
                    && t - b < (u - y) / 3.
                    && p.iter()
                        .all(|(a, c)| (*a == *l || *a == *h) || (*c == *b || *c == *t)) =>
            {
                plus = Some((*x, *r, *y))
            }
            _ => return None,
        }
    }
    match (bar, plus, shape.contours.len()) {
        (Some(_), None, 1) => Some("minus"),
        (Some((a, b, top)), Some((x, r, y)), 2) if a == x && b == r && top < y => Some("plusminus"),
        _ => None,
    }
}

fn mapping(doc: &Document, font: &Dictionary) -> Option<lopdf::Stream> {
    if font.get(b"Subtype").ok()?.as_name().ok()? != b"Type1" {
        return None;
    }
    let first = font.get(b"FirstChar").ok()?.as_i64().ok()?;
    let last = font.get(b"LastChar").ok()?.as_i64().ok()?;
    // Require a sparse symbol subset, not a regular font or a numeric table font.
    if first < 44 || last > 57 || first > last {
        return None;
    }
    let widths = font.get(b"Widths").ok()?.as_array().ok()?;
    if widths.len() != (last - first + 1) as usize {
        return None;
    }
    let descriptor = doc
        .get_dictionary(font.get(b"FontDescriptor").ok()?.as_reference().ok()?)
        .ok()?;
    let file = doc
        .get_object(descriptor.get(b"FontFile3").ok()?.as_reference().ok()?)
        .ok()?
        .as_stream()
        .ok()?;
    let data = file.get_plain_content().ok()?;
    let table = cff::Table::parse(&data)?;
    if table.number_of_glyphs() > 4 {
        return None;
    }
    let mut diff = Vec::new();
    for (i, w) in widths.iter().enumerate() {
        let code = first + i as i64;
        if w.as_float().ok()? == 0. || code == 44 {
            continue;
        }
        let name = *[
            "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
        ]
        .get(code.checked_sub(48)? as usize)?;
        let glyph = table.glyph_index_by_name(name)?;
        let mut shape = Shape::default();
        table.outline(glyph, &mut shape).ok()?;
        let target = match symbol(&shape)? {
            "minus" => "2212",
            "plusminus" => "00B1",
            _ => return None,
        };
        diff.push(format!("<{code:02X}> <{target}>"));
    }
    if diff.is_empty() {
        return None;
    }
    let cmap=format!("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Symbol-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<00> <FF>\nendcodespacerange\n{} beginbfchar\n{}\nendbfchar\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n",diff.len(),diff.join("\n"));
    Some(lopdf::Stream::new(dictionary! {}, cmap.into_bytes()))
}
pub(super) fn extraction_copy(doc: &mut Document) -> Option<Vec<u8>> {
    let changes: Vec<_> = doc
        .objects
        .iter()
        .filter_map(|(id, o)| Some((*id, mapping(doc, o.as_dict().ok()?)?)))
        .collect();
    if changes.is_empty() {
        return None;
    }
    for (id, encoding) in changes {
        let map = doc.add_object(encoding);
        let font = doc.get_object_mut(id).ok()?.as_dict_mut().ok()?;
        font.set("ToUnicode", Object::Reference(map));
    }
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).ok()?;
    Some(bytes)
}

#[test]
fn rejects_digit_and_accepts_math_shapes() {
    let mut shape = Shape::default();
    shape.move_to(0., 20.);
    shape.line_to(0., 25.);
    shape.line_to(50., 25.);
    shape.line_to(50., 20.);
    assert_eq!(symbol(&shape), Some("minus"));
    shape.contours.push(vec![
        (20., 30.),
        (30., 30.),
        (30., 50.),
        (50., 50.),
        (50., 60.),
        (30., 60.),
        (30., 80.),
        (20., 80.),
        (20., 60.),
        (0., 60.),
        (0., 50.),
        (20., 50.),
    ]);
    assert_eq!(symbol(&shape), Some("plusminus"));
    shape.curve_to(0., 0., 0., 0., 0., 0.);
    assert_eq!(symbol(&shape), None);
}
