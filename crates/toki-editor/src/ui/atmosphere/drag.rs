use super::*;
use glam::{IVec2, UVec2};

pub(super) fn regions_mut(data: &mut Atmosphere, channel: Channel) -> Option<&mut Vec<Region>> {
    match channel {
        Channel::Leaves => Some(&mut data.leaves.sources),
        Channel::Embers => Some(&mut data.embers.sources),
        Channel::Wind => Some(&mut data.wind.windbreaks),
        _ => None,
    }
}

pub(super) fn draw_region(a: [i32; 2], b: [i32; 2]) -> Region {
    Region {
        position: std::array::from_fn(|i| a[i].min(b[i])),
        size: std::array::from_fn(|i| a[i].abs_diff(b[i]).max(1)),
    }
}

pub(super) enum Drag {
    Corner([i32; 2], Option<Region>),
    Move(Region, [i32; 2]),
}

impl Drag {
    pub(super) fn move_region(region: Region, at: [i32; 2]) -> Self {
        Self::Move(region, at)
    }
    pub(super) fn update(&self, at: [i32; 2]) -> Region {
        match *self {
            Self::Corner(origin, _) => draw_region(origin, at),
            Self::Move(r, start) => Region {
                position: std::array::from_fn(|i| {
                    r.position[i].saturating_add(at[i].saturating_sub(start[i]))
                }),
                size: r.size,
            },
        }
    }
}

fn rect(ctx: &EditorViewportContext, r: &Region) -> Option<egui::Rect> {
    ctx.bounds_to_screen(IVec2::from(r.position), UVec2::from(r.size))
}

impl Panel {
    pub(super) fn cancel_region(&mut self, data: &mut Atmosphere) {
        self.drawing = false;
        let Some(drag) = self.drag.take() else { return };
        let Some(regions) = regions_mut(data, self.selected) else {
            return;
        };
        let Some(region) = regions.get_mut(self.region) else {
            return;
        };
        match drag {
            Drag::Corner(_, None) => {
                regions.remove(self.region);
            }
            Drag::Corner(_, Some(old)) | Drag::Move(old, _) => *region = old,
        }
    }

    pub(super) fn paint_regions(
        &self,
        ui: &egui::Ui,
        ctx: &EditorViewportContext,
        data: &Atmosphere,
    ) {
        let (regions, color) = match self.selected {
            Channel::Wind => (&data.wind.windbreaks, egui::Color32::LIGHT_BLUE),
            Channel::Leaves => (&data.leaves.sources, egui::Color32::LIGHT_GREEN),
            Channel::Embers => (&data.embers.sources, egui::Color32::GOLD),
            _ => return,
        };
        let painter = ui.painter().with_clip_rect(ctx.display_rect());
        for (i, r) in regions.iter().enumerate() {
            if let Some(bounds) = rect(ctx, r) {
                let line: f32 = if self.region == i { 2. } else { 1. };
                painter.rect_stroke(
                    bounds,
                    1.,
                    egui::Stroke::new(line, color),
                    egui::StrokeKind::Outside,
                );
                painter.circle_filled(bounds.right_bottom(), 4., color);
                painter.text(
                    bounds.left_top(),
                    egui::Align2::LEFT_BOTTOM,
                    format!("#{}", i + 1),
                    egui::FontId::monospace(12.),
                    color,
                );
            }
        }
    }

    fn begin(&mut self, regions: &mut Vec<Region>, ctx: &EditorViewportContext, pos: egui::Pos2) {
        let start = ctx.screen_to_world(pos).floor().as_ivec2().to_array();
        if self.drawing && regions.len() < 64 {
            self.region = regions.len();
            regions.push(draw_region(start, start));
            self.drag = Some(Drag::Corner(start, None));
            self.drawing = false;
            return;
        }
        for (i, r) in regions.iter().enumerate().rev() {
            let Some(bounds) = rect(ctx, r) else {
                continue;
            };
            if bounds.right_bottom().distance(pos) < 7. {
                self.drag = Some(Drag::Corner(r.position, Some(*r)));
            } else if bounds.contains(pos) {
                self.drag = Some(Drag::move_region(*r, start));
            } else {
                continue;
            }
            self.region = i;
            break;
        }
    }

    pub(super) fn pointer(
        &mut self,
        r: &egui::Response,
        ctx: &EditorViewportContext,
        data: &mut Atmosphere,
    ) {
        let Some(regions) = regions_mut(data, self.selected) else {
            return;
        };
        if r.drag_started_by(egui::PointerButton::Primary) {
            if let Some(start) = r
                .ctx
                .input(|i| i.pointer.press_origin())
                .filter(|p| ctx.contains_screen_pos(*p))
            {
                self.begin(regions, ctx, start);
            }
        }
        if let Some((drag, region)) = self.drag.as_ref().zip(regions.get_mut(self.region)) {
            if let Some(pos) = r.interact_pointer_pos() {
                *region = drag.update(ctx.screen_to_world(pos).floor().as_ivec2().to_array());
            }
        }
        if r.drag_stopped() || !r.ctx.input(|i| i.pointer.primary_down()) {
            self.drag = None;
        }
    }
}
