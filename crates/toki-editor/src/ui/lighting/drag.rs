use super::*;

enum Handle {
    Centre([i32; 2]),
    Radius([i32; 2]),
    Paint([i32; 2]),
}

pub(super) struct Drag {
    handle: Handle,
    pub(super) draft: SceneLighting,
}

fn anchor(light: &Light, lookup: &impl Fn(u32) -> Option<[i32; 2]>) -> Option<[i32; 2]> {
    light.attachment.map_or(Some([0, 0]), lookup)
}

pub(super) fn detach(lamp: &mut Light, lookup: impl Fn(u32) -> Option<[i32; 2]>) {
    if let Some(origin) = anchor(lamp, &lookup) {
        lamp.position = center(lamp, origin);
    }
    lamp.attachment = None;
}

fn near(a: [i32; 2], b: [i32; 2]) -> bool {
    (0..2).all(|axis| a[axis].abs_diff(b[axis]) <= 5)
}

fn center(light: &Light, origin: [i32; 2]) -> [i32; 2] {
    std::array::from_fn(|i| origin[i].saturating_add(light.position[i]))
}

fn lamp_handle(
    data: &SceneLighting,
    selected: usize,
    point: [i32; 2],
    lookup: &impl Fn(u32) -> Option<[i32; 2]>,
) -> Option<(usize, Handle)> {
    for (index, lamp) in data.lights.iter().enumerate().rev() {
        let Some(origin) = anchor(lamp, lookup) else {
            continue;
        };
        if near(center(lamp, origin), point) {
            return Some((index, Handle::Centre(origin)));
        }
    }
    let lamp = data.lights.get(selected)?;
    let c = center(lamp, anchor(lamp, lookup)?);
    let knob = [c[0].saturating_add(lamp.radius.round() as i32), c[1]];
    near(knob, point).then_some((selected, Handle::Radius(c)))
}

impl Panel {
    pub(super) fn duplicate(&mut self, data: &mut SceneLighting) {
        let Some(mut lamp) = data.lights.get(self.selected).cloned() else {
            return;
        };
        lamp.position = lamp.position.map(|x| x.saturating_add(8));
        self.insert_lamp(data, lamp);
    }

    pub(super) fn begin_drag(
        &mut self,
        start: [i32; 2],
        data: &SceneLighting,
        lookup: impl Fn(u32) -> Option<[i32; 2]>,
    ) {
        self.drag = None;
        let handle = match self.tool {
            Tool::Lamps => {
                let Some((index, handle)) = lamp_handle(data, self.selected, start, &lookup) else {
                    return;
                };
                self.selected = index;
                handle
            }
            Tool::Paint if !self.erase => Handle::Paint(self.snapped(start)),
            _ => return,
        };
        self.drag = Some(Drag {
            handle,
            draft: data.clone(),
        });
    }

    pub(super) fn drag_to(&mut self, at: [i32; 2], data: &SceneLighting) {
        let Some(Drag { handle, draft }) = &mut self.drag else {
            return;
        };
        match *handle {
            Handle::Centre(origin) => {
                draft.lights[self.selected].position =
                    std::array::from_fn(|i| at[i].saturating_sub(origin[i]));
            }
            Handle::Radius(c) => {
                let delta =
                    glam::IVec2::from_array(at).as_vec2() - glam::IVec2::from_array(c).as_vec2();
                draft.lights[self.selected].radius = delta.length().round().clamp(1., 8192.);
            }
            Handle::Paint(start) => {
                draft.paint.clone_from(&data.paint);
                paint(draft, start, at, self.material, self.layer);
            }
        }
    }

    fn snapped(&self, point: [i32; 2]) -> [i32; 2] {
        if self.snap {
            point.map(|x| x.div_euclid(8) * 8)
        } else {
            point
        }
    }

    fn click(
        &mut self,
        data: &mut SceneLighting,
        raw: [i32; 2],
        lookup: &impl Fn(u32) -> Option<[i32; 2]>,
    ) {
        let at = self.snapped(raw);
        match self.tool {
            Tool::Effects => {
                self.origin = at;
                self.tick = 0;
                self.start = None;
            }
            Tool::Paint if self.erase => {
                if let Some(i) = data.paint.iter().rposition(|p| {
                    (0..2).all(|i| {
                        raw[i] >= p.position[i] && raw[i].abs_diff(p.position[i]) < p.size[i]
                    })
                }) {
                    data.paint.remove(i);
                }
            }
            Tool::Paint => paint(data, at, at, self.material, self.layer),
            Tool::Lamps => {
                if let Some((index, _)) = lamp_handle(data, self.selected, raw, lookup) {
                    self.selected = index;
                } else {
                    self.place(data, at);
                }
            }
        }
    }

    pub(super) fn pointer(
        &mut self,
        r: &egui::Response,
        ctx: &EditorViewportContext,
        data: &mut SceneLighting,
        scene: &Scene,
    ) {
        let pixel = |pos: egui::Pos2| ctx.screen_to_world(pos).floor().as_ivec2().to_array();
        let Some(pos) = r
            .interact_pointer_pos()
            .filter(|pos| ctx.contains_screen_pos(*pos))
        else {
            if r.drag_stopped() {
                self.drag = None;
            }
            return;
        };
        let lookup = |id| scene.get_entity(id).map(entity_center);
        let raw = pixel(pos);
        if r.clicked() {
            self.click(data, raw, &lookup);
        }
        if r.drag_started() {
            let start = r
                .ctx
                .input(|i| i.pointer.press_origin())
                .map(pixel)
                .unwrap_or(raw);
            self.begin_drag(start, data, lookup);
        }
        self.drag_to(self.snapped(raw), data);
        if r.drag_stopped() {
            if let Some(drag) = self.drag.take() {
                *data = drag.draft;
            }
        }
    }
}
