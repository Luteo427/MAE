use crate::{Controls, Result};
/// Metres and metres per second. Identity axes are +X right, +Y up, +Z forward.
#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct Listener {
    pub body: Body,
    pub forward: [f32; 3],
    pub up: [f32; 3],
}
impl Default for Listener {
    fn default() -> Self {
        Self {
            body: Body::default(),
            forward: [0., 0., 1.],
            up: [0., 1., 0.],
        }
    }
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: [f32; 3]) -> Result<[f32; 3]> {
    let n = dot(v, v).sqrt();
    if !n.is_finite() || n < 1e-6 {
        return Err("Invalid listener basis".into());
    }
    Ok(v.map(|x| x / n))
}
impl Controls {
    pub fn set_world(&self, source: Body, listener: Listener) -> Result<()> {
        if [
            source.position,
            source.velocity,
            listener.body.position,
            listener.body.velocity,
        ]
        .iter()
        .flatten()
        .any(|v| !v.is_finite())
        {
            return Err("Invalid spatial attributes".into());
        }
        let forward = unit(listener.forward)?;
        let right = unit(cross(listener.up, forward))?;
        let up = cross(forward, right);
        let d = std::array::from_fn(|i| source.position[i] - listener.body.position[i]);
        self.set_position(dot(d, right), dot(d, up), dot(d, forward));
        let ratio = if let Ok(axis) = unit(d) {
            let c = 343.;
            let speed = |v| dot(v, axis).clamp(-0.9 * c, 0.9 * c);
            ((c + speed(listener.body.velocity)) / (c + speed(source.velocity))).clamp(0.25, 4.)
        } else {
            1.
        };
        self.set_doppler(ratio);
        Ok(())
    }
}
