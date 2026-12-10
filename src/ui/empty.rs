//! What a page or list shows when it has nothing to list: a title and a hint, centered in the
//! space the content would fill.
use super::*;

const TITLE_SIZE: f32 = 27.;
const DETAIL_SIZE: f32 = 17.;

/// Centers the message in the rest of the page. Call it where the list would start.
pub(super) fn page(ui: &Ui, theme: &Theme, title: &str, detail: &str) {
    let area = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    paint(ui, theme, area, TITLE_SIZE, title, detail);
}
/// The smaller message of a list inside a card or dialog. It reserves its own height.
pub(super) fn list(ui: &mut Ui, theme: &Theme, title: &str, detail: &str) {
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.), Sense::hover());
    paint(ui, theme, area, 19., title, detail);
}
/// Centers the message in `area` and returns the bottom of its text.
pub(super) fn paint(
    ui: &Ui,
    theme: &Theme,
    area: Rect,
    title_size: f32,
    title: &str,
    detail: &str,
) -> f32 {
    let layout = |text: &str, font, tint| {
        let mut job = egui::text::LayoutJob::simple(
            text.to_owned(),
            font,
            color(tint),
            (area.width() - 32.).clamp(100., 640.),
        );
        job.halign = Align::Center;
        ui.painter().layout_job(job)
    };
    let semibold = FontId::new(title_size, FontFamily::Name("semibold".into()));
    let detail_size = DETAIL_SIZE * (title_size / TITLE_SIZE).max(0.85);
    let title = layout(title, semibold, theme.text);
    let detail = layout(detail, FontId::proportional(detail_size), theme.muted);
    let gap = title_size * 0.4;
    let height = title.size().y + gap + detail.size().y;
    let top = (area.center().y - height / 2.).max(area.top() + 8.);
    let detail_top = top + title.size().y + gap;
    let bottom = detail_top + detail.size().y;
    let x = area.center().x;
    ui.painter().galley(pos2(x, top), title, color(theme.text));
    ui.painter()
        .galley(pos2(x, detail_top), detail, color(theme.muted));
    bottom
}
pub(super) fn paint_page(ui: &Ui, theme: &Theme, area: Rect, title: &str, detail: &str) -> f32 {
    paint(ui, theme, area, TITLE_SIZE, title, detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_centered_both_ways_and_wrap_in_narrow_areas() {
        for (width, height) in [(900., 600.), (260., 400.)] {
            let ctx = buttons::tests::context();
            let area = Rect::from_min_size(pos2(40., 60.), vec2(width, height));
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let detail = "Try another folder, search or engine to see more of your items.";
                    paint_page(ui, &Theme::dark(), area, "No matching items", detail);
                });
            });
            let mut bounds = Rect::NOTHING;
            for shape in &output.shapes {
                if let Shape::Text(text) = &shape.shape {
                    let rect = text.visual_bounding_rect();
                    assert!((rect.center().x - area.center().x).abs() <= 1.5, "{rect:?}");
                    bounds = bounds.union(rect);
                }
            }
            assert!(area.contains_rect(bounds));
            assert!((bounds.center().y - area.center().y).abs() <= 8.);
        }
    }
}
