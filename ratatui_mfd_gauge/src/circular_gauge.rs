// adapted from https://github.com/SimonRenblad/pomodust/blob/main/src/main.rs#L1
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Layout, Rect},
    style::Color,
    symbols::Marker,
    widgets::{
        Block, Widget,
        canvas::{Canvas, Circle, Context, Line, Painter, Shape},
    },
};
use std::{cmp::min, f64::consts::PI};

#[derive(Default, Debug)]
pub struct Sector {
    pub radius: f64,
    pub x: f64,
    pub y: f64,
    pub theta: f64,
    pub offset_angle: f64,
    pub canvas_x_res: usize,
    pub canvas_y_res: usize,
}

impl Sector {
    pub fn new(
        radius: f64,
        x: f64,
        y: f64,
        theta: f64,
        offset_angle: f64,
        canvas_x_res: usize,
        canvas_y_res: usize,
    ) -> Self {
        Self {
            radius,
            x,
            y,
            theta,
            offset_angle,
            canvas_x_res,
            canvas_y_res,
        }
    }

    pub fn theta(mut self, theta: f64) -> Self {
        self.theta = theta;
        self
    }

    pub fn theta_deg(mut self, deg: f64) -> Self {
        self.theta = deg.to_radians();
        self
    }

    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    pub fn position(mut self, x: f64, y: f64) -> Self {
        self.x = x;
        self.y = y;
        self
    }

    // workaround to avoid forking and altering the Canvas to get the resolution from private members
    pub fn resolution(mut self, canvas_x_res: usize, canvas_y_res: usize) -> Self {
        self.canvas_x_res = canvas_x_res;
        self.canvas_y_res = canvas_y_res;
        self
    }

    pub fn offset_deg(mut self, offset: f64) -> Self {
        self.offset_angle = offset.to_radians();
        self
    }
}

impl Shape for Sector {
    fn draw(&self, painter: &mut Painter<'_, '_>) {
        // get the resolution of the painter and scan all of them as we want a
        // filled shape (actually not a ton of good solutions of this on a canvas)
        let bounds = painter.bounds();
        let x_bounds = bounds.0;
        let y_bounds = bounds.1;
        let x_origin = x_bounds[0].clone();
        let y_origin = y_bounds[0].clone();
        let x_range = (x_bounds[1] - x_bounds[0]).abs();
        let y_range = (y_bounds[1] - y_bounds[0]).abs();
        let cell_width = x_range / f64::from(self.canvas_x_res as u32);
        let cell_height = y_range / f64::from(self.canvas_y_res as u32);

        let x_start_edge = self.x - self.radius - x_origin;
        let start_x = (x_start_edge / cell_width).floor().max(0.0) as usize;

        let x_end_edge = self.x + self.radius - x_origin;
        let end_x = (x_end_edge / cell_width)
            .ceil()
            .min(f64::from(self.canvas_x_res as u32)) as usize;

        let y_start_edge = self.y - self.radius - y_origin;
        let start_y = (y_start_edge / cell_height).floor().max(0.0) as usize;

        let y_end_edge = self.y + self.radius - y_origin;
        let end_y = (y_end_edge / cell_height)
            .ceil()
            .min(f64::from(self.canvas_y_res as u32)) as usize;

        for x in start_x..end_x {
            let x_f = f64::from(x as u32);
            let x_sample = cell_width * (x_f + 0.5) + x_origin;
            for y in start_y..end_y {
                let y_f = f64::from(y as u32);
                let y_sample = cell_height * (y_f + 0.5) + y_origin;
                // cartesian coords with origin as reference
                let x_rel = x_sample - self.x;
                let y_rel = y_sample - self.y;
                let distance = (x_rel.powf(2.0) + y_rel.powf(2.0)).sqrt();
                let mut angle = x_rel.atan2(y_rel);
                if x_rel < 0.0 {
                    angle = 2.0 * PI + angle;
                }
                if distance < self.radius {
                    angle -= self.offset_angle;
                    angle = angle.rem_euclid(2.0 * PI);
                    if angle < self.theta {
                        if let Some((x, y)) = painter.get_point(x_sample, y_sample) {
                            painter.paint(x, y, Color::Reset);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Default, Debug)]
pub enum Direction {
    #[default]
    Clockwise,
    CounterClockwise,
}

fn points_per_cell(marker: Marker) -> (usize, usize) {
    match marker {
        Marker::Block | Marker::Dot | Marker::Bar => (1, 1),
        Marker::HalfBlock => (1, 2),
        Marker::Quadrant => (2, 2),
        Marker::Sextant => (2, 3),
        Marker::Octant | Marker::Braille => (2, 4),
        _ => unreachable!(),
    }
}

#[derive(Debug)]
pub struct CircularArc {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    // polar coordinate form, i.e. start from x axis anti clockwise
    pub start_angle_deg: i32,
    pub stop_angle_deg: i32,
    pub color: Color,
}

impl CircularArc {
    pub const fn new(
        x: f64,
        y: f64,
        radius: f64,
        start_angle_deg: i32,
        stop_angle_deg: i32,
        color: Color,
    ) -> Self {
        Self {
            x,
            y,
            radius,
            start_angle_deg,
            stop_angle_deg,
            color,
        }
    }
}

impl Shape for CircularArc {
    fn draw(&self, painter: &mut Painter<'_, '_>) {
        for angle in self.start_angle_deg..self.stop_angle_deg {
            let radians = f64::from(angle).to_radians();
            let circle_x = self.radius.mul_add(radians.cos(), self.x);
            let circle_y = self.radius.mul_add(radians.sin(), self.y);
            if let Some((x, y)) = painter.get_point(circle_x, circle_y) {
                painter.paint(x, y, self.color);
            }
        }
    }
}

#[derive(Debug)]
pub struct CircularGauge<'a> {
    block: Option<Block<'a>>,
    ratio: f64,
    filled: bool,
    direction: Direction,
    start_angle: f64,
    stop_angle: f64,
    marker: Marker,
    border: bool,
    start_mark: bool,
    stop_mark: bool,
}

impl Default for CircularGauge<'_> {
    fn default() -> Self {
        Self {
            block: None,
            ratio: 0f64,
            filled: true,
            direction: Direction::Clockwise,
            start_angle: 0f64,
            stop_angle: 2.0 * PI,
            marker: Marker::Braille,
            border: true,
            start_mark: true,
            stop_mark: false,
        }
    }
}

impl<'a> CircularGauge<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    pub fn filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    pub fn marker(mut self, marker: Marker) -> Self {
        self.marker = marker;
        self
    }

    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    pub fn start_angle_deg(mut self, angle: f64) -> Self {
        self.start_angle = angle.to_radians();
        self
    }

    pub fn start_angle(mut self, angle: f64) -> Self {
        self.start_angle = angle;
        self
    }

    pub fn stop_angle_deg(mut self, angle: f64) -> Self {
        self.stop_angle = angle.to_radians();
        self
    }

    pub fn stop_angle(mut self, angle: f64) -> Self {
        self.stop_angle = angle;
        self
    }

    pub fn ratio(mut self, ratio: f64) -> Self {
        self.ratio = ratio;
        self
    }

    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    pub fn start_mark(mut self, start_mark: bool) -> Self {
        self.start_mark = start_mark;
        self
    }

    pub fn stop_mark(mut self, stop_mark: bool) -> Self {
        self.stop_mark = stop_mark;
        self
    }

    fn draw_border(&self, ctx: &mut Context) {
        ctx.draw(&CircularArc {
            x: 5.0,
            y: 5.0,
            radius: 4.5,
            // transform the clock style angle to polar coordinate
            start_angle_deg: 90 - self.stop_angle.to_degrees() as i32,
            stop_angle_deg: 90 - self.start_angle.to_degrees() as i32,
            color: Color::Reset,
        });
    }

    fn draw_start_mark(&self, ctx: &mut Context) {
        let offset_x = self.start_angle.sin() * 4.3;
        let offset_y = self.start_angle.cos() * 4.3;
        ctx.draw(&Line {
            x1: 5.0,
            y1: 5.0,
            x2: 5.0 + offset_x,
            y2: 5.0 + offset_y,
            color: Color::Reset,
        });
    }

    fn draw_stop_mark(&self, ctx: &mut Context) {
        let offset_x = self.stop_angle.sin() * 4.3;
        let offset_y = self.stop_angle.cos() * 4.3;
        ctx.draw(&Line {
            x1: 5.0,
            y1: 5.0,
            x2: 5.0 + offset_x,
            y2: 5.0 + offset_y,
            color: Color::Reset,
        });
    }

    fn draw_common(&self, ctx: &mut Context) {
        if self.border {
            self.draw_border(ctx);
        }
        if self.start_mark {
            self.draw_start_mark(ctx);
        }
        if self.stop_mark {
            self.draw_stop_mark(ctx);
        }
    }

    fn render_filled(self, area: Rect, buf: &mut Buffer) {
        let (x_scale, y_scale) = points_per_cell(self.marker);
        let x_res = x_scale * area.width as usize;
        let y_res = y_scale * area.height as usize;

        let progress = 360.0 * self.ratio;

        let offset = match self.direction {
            Direction::Clockwise => self.start_angle,
            Direction::CounterClockwise => self.start_angle - progress,
        };

        let sector = Sector::default()
            .position(5.0, 5.0)
            .radius(4.5)
            .theta_deg(progress)
            .resolution(x_res, y_res)
            .offset_deg(offset);

        Canvas::default()
            .y_bounds([0.0, 10.0])
            .x_bounds([0.0, 10.0])
            .marker(self.marker)
            .paint(|ctx| {
                self.draw_common(ctx);
                ctx.draw(&sector)
            })
            .render(area, buf);
    }

    fn render_unfilled(self, area: Rect, buf: &mut Buffer) {
        let theta = (self.ratio * 360.0).to_radians();
        let end_angle = match self.direction {
            Direction::Clockwise => self.start_angle + theta,
            Direction::CounterClockwise => self.start_angle - theta,
        };
        let moving_x = theta.sin() * 4.3;
        let moving_y = theta.cos() * 4.3;
        Canvas::default()
            .y_bounds([0.0, 10.0])
            .x_bounds([0.0, 10.0])
            .marker(self.marker)
            .paint(|ctx| {
                self.draw_common(ctx);
                // progress mark
                ctx.draw(&Line {
                    x1: 5.0,
                    y1: 5.0,
                    x2: 5.0 + moving_x,
                    y2: 5.0 + moving_y,
                    color: Color::Reset,
                });
            })
            .render(area, buf);
    }
}

impl Widget for CircularGauge<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // add surrounding block if any
        let mut inner = area;
        if let Some(ref block) = self.block {
            inner = block.inner(area);
            block.render(area, buf);
        }
        if self.filled {
            self.render_filled(inner, buf);
        } else {
            self.render_unfilled(inner, buf);
        }
    }
}
