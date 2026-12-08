use std::f64::consts::{FRAC_PI_2, TAU};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect {
    pub origin: [f64; 2],
    pub size: [f64; 2],
}

impl Rect {
    pub fn end(self, axis: usize) -> f64 {
        self.origin[axis] + self.size[axis]
    }

    pub fn contains(self, other: Self) -> bool {
        (0..2).all(|i| {
            self.origin[i] <= other.origin[i] + 0.001 && self.end(i) + 0.001 >= other.end(i)
        })
    }

    pub fn union(self, other: Self) -> Self {
        let origin = std::array::from_fn(|i| self.origin[i].min(other.origin[i]));
        let size = std::array::from_fn(|i| self.end(i).max(other.end(i)) - origin[i]);
        Self { origin, size }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Camera {
    pub center: [f64; 2],
    pub zoom: f64,
}

impl Camera {
    pub fn viewport(self, screen: [f64; 2]) -> Rect {
        let size = screen.map(|v| v / self.zoom);
        let origin = std::array::from_fn(|i| self.center[i] - size[i] / 2.0);
        Rect { origin, size }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Glide {
    center: [f64; 2],
    heading: f64,
    time: f64,
    course: f64,
    height: f64,
}

// Coordinates use logical units so a Retina display does not double the flight speed.
fn far_zoom(image: [f64; 2], screen: [f64; 2]) -> f64 {
    0.40_f64
        .max(screen[0] / (0.19 * image[0]))
        .max(screen[1] / (0.19 * image[1]))
}

fn flight_area(image: [f64; 2], screen: [f64; 2]) -> Rect {
    let far = far_zoom(image, screen);
    let origin = std::array::from_fn(|i| screen[i] / (2.0 * far) + (image[i] * 0.017).min(125.0));
    Rect {
        origin,
        size: std::array::from_fn(|i| image[i] - 2.0 * origin[i]),
    }
}

fn edge_pressure(distance: f64) -> f64 {
    let t = (1.0 - distance / 560.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Glide {
    pub fn new(image: [f64; 2], screen: [f64; 2], salt: u64) -> Self {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let mut seed = time.as_nanos() as u64 ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut random = || {
            seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut bits = seed;
            bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((bits ^ (bits >> 31)) >> 11) as f64 / ((1u64 << 53) as f64)
        };
        let area = flight_area(image, screen);
        Self {
            center: std::array::from_fn(|i| {
                area.origin[i] + (0.15 + 0.70 * random()) * area.size[i]
            }),
            heading: TAU * random(),
            time: 0.0,
            course: TAU * random(),
            height: TAU * random(),
        }
    }

    fn phase(self) -> f64 {
        0.078 * self.time + 0.25 * (0.023 * self.time + self.course).sin() + self.height
    }

    pub fn camera(self, image: [f64; 2], screen: [f64; 2]) -> Camera {
        let far = far_zoom(image, screen);
        let near = 1.05_f64.max(far * 1.4);
        Camera {
            center: self.center,
            zoom: near * (far / near).powf(0.5 + 0.5 * self.phase().sin()),
        }
    }

    pub fn advance(
        mut self,
        image: [f64; 2],
        screen: [f64; 2],
        seconds: f64,
        speed_factor: f64,
    ) -> Self {
        let area = flight_area(image, screen);
        let steps = (seconds / 0.1).ceil().max(1.0) as u32;
        let dt = seconds / f64::from(steps);
        for _ in 0..steps {
            let zoom = self.camera(image, screen).zoom;
            let phase = self.phase();
            let retreat = phase.cos().max(0.0);
            let side = if ((phase + FRAC_PI_2) / TAU).floor().rem_euclid(2.0) == 0.0 {
                1.0
            } else {
                -1.0
            };
            let turn =
                0.010 * (0.036 * self.time + self.course).sin() + side * 0.066 * retreat * retreat;
            let low: [f64; 2] =
                std::array::from_fn(|i| edge_pressure((self.center[i] - area.origin[i]) * zoom));
            let high: [f64; 2] =
                std::array::from_fn(|i| edge_pressure((area.end(i) - self.center[i]) * zoom));
            let pressure = low.into_iter().chain(high).fold(0.0_f64, f64::max);
            let inward = (low[1] - high[1]).atan2(low[0] - high[0]) - self.heading;
            let avoid = 0.21 * inward.sin() + 0.057 * (1.0 - inward.cos());
            self.heading += dt * (turn * (1.0 - pressure) + avoid * pressure);
            let speed = speed_factor
                * (28.0 + 4.0 * (0.049 * self.time + self.course).sin())
                * (1.0 - 0.28 * pressure)
                / zoom;
            for (i, direction) in [self.heading.cos(), self.heading.sin()]
                .into_iter()
                .enumerate()
            {
                let against_wall = if direction < 0.0 { low[i] } else { high[i] };
                self.center[i] += dt * speed * direction * (1.0 - against_wall);
            }
            self.time += dt;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_inward_from_edges_and_corners() {
        let image = [19621.0, 13872.0];
        for screen in [[1250.0, 760.0], [1496.0, 939.0], [3840.0, 2160.0]] {
            let area = flight_area(image, screen);
            for x in -1..=1_i32 {
                for y in -1..=1_i32 {
                    if x == 0 && y == 0 {
                        continue;
                    }
                    for offset in [1.0, 100.0, 650.0] {
                        for phase in [0.0, FRAC_PI_2, 2.0 * FRAC_PI_2, 3.0 * FRAC_PI_2] {
                            let center = std::array::from_fn(|i| match [x, y][i] {
                                -1 => area.origin[i] + offset,
                                1 => area.end(i) - offset,
                                _ => area.origin[i] + area.size[i] / 2.0,
                            });
                            let distance = |g: Glide| {
                                [x, y]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, d)| match d {
                                        -1 => g.center[i] - area.origin[i],
                                        1 => area.end(i) - g.center[i],
                                        _ => f64::INFINITY,
                                    })
                                    .fold(f64::INFINITY, f64::min)
                            };
                            let mut glide = Glide {
                                center,
                                heading: f64::from(y).atan2(f64::from(x)),
                                time: 0.0,
                                course: 0.45,
                                height: phase,
                            };
                            let mut closest = distance(glide);
                            for _ in 0..3420 {
                                glide = glide.advance(image, screen, 1.0 / 60.0, 1.0);
                                let view = glide.camera(image, screen).viewport(screen);
                                assert!(
                                    Rect {
                                        origin: [0.0; 2],
                                        size: image
                                    }
                                    .contains(view)
                                );
                                closest = closest.min(distance(glide));
                            }
                            assert!(closest > 0.0 && distance(glide) > closest + 140.0);
                        }
                    }
                }
            }
        }
    }
}
