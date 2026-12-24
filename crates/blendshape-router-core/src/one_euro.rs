// The number filter is a translation of the One Euro filter of Jaan Tollander de Balsch:
//
// MIT License
//
// Copyright (c) 2018 Jaan Tollander de Balsch
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! One Euro filters: a slow movement is smoothed, a fast one passes almost without a delay.
use crate::chain::{Step, invalid};
use crate::rotation::Rotation;
use crate::{Quaternion, Result, Timestamp};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Settings {
    minimum_cutoff: f64,
    beta: f64,
    derivative_cutoff: f64,
}

impl Settings {
    fn new(minimum_cutoff: f64, beta: f64, derivative_cutoff: f64) -> Result<Self> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let beta_fits = beta.is_finite() && beta >= 0.0;
        if !(positive(minimum_cutoff) && positive(derivative_cutoff) && beta_fits) {
            return invalid("cutoffs must be above 0 and beta must be at least 0");
        }
        Ok(Self { minimum_cutoff, beta, derivative_cutoff })
    }

    /// Parts of the new speed and of the new value that are taken.
    fn speed_part(&self, seconds: f64) -> f64 {
        part(seconds, self.derivative_cutoff)
    }
    fn value_part(&self, seconds: f64, speed: f64) -> f64 {
        part(seconds, self.minimum_cutoff + self.beta * speed)
    }
}

fn part(seconds: f64, cutoff: f64) -> f64 {
    let r = TAU * cutoff * seconds;
    r / (r + 1.0)
}

/// Last filtered value, last speed and their time.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Last<V, S> {
    value: V,
    speed: S,
    time: Timestamp,
}

impl<V, S> Last<V, S> {
    /// Seconds since the last value, `None` if the time has not moved.
    fn seconds(&self, time: Timestamp) -> Option<f64> {
        let nanos = time.as_nanos().saturating_sub(self.time.as_nanos());
        (nanos > 0).then_some(nanos as f64 / 1e9)
    }
}

/// One Euro filter for numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OneEuro {
    settings: Settings,
    last: Option<Last<f64, f64>>,
}

impl OneEuro {
    /// Usual start: `minimum_cutoff` 1, `beta` 0, `derivative_cutoff` 1. The cutoffs are in hertz. A
    /// smaller `minimum_cutoff` smooths more, a larger `beta` makes the delay of a fast movement
    /// smaller.
    pub fn new(minimum_cutoff: f64, beta: f64, derivative_cutoff: f64) -> Result<Self> {
        Ok(Self { settings: Settings::new(minimum_cutoff, beta, derivative_cutoff)?, last: None })
    }
}

impl Step<f64> for OneEuro {
    fn apply(&mut self, value: f64, time: Timestamp) -> f64 {
        let (mut result, mut speed) = (value, 0.0);
        if let Some(last) = self.last {
            let Some(seconds) = last.seconds(time) else { return last.value };
            let new_speed = (value - last.value) / seconds;
            speed = last.speed + self.settings.speed_part(seconds) * (new_speed - last.speed);
            let part = self.settings.value_part(seconds, speed.abs());
            result = last.value + part * (value - last.value);
        }
        self.last = Some(Last { value: result, speed, time });
        result
    }
    fn reset(&mut self) {
        self.last = None;
    }
}

/// One Euro filter for rotations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotationOneEuro {
    settings: Settings,
    /// The speed is an axis multiplied by radians per second.
    last: Option<Last<Rotation, [f64; 3]>>,
}

impl RotationOneEuro {
    /// Usual start: `minimum_cutoff` 1, `beta` 0, `derivative_cutoff` 1. See [`OneEuro::new`].
    pub fn new(minimum_cutoff: f64, beta: f64, derivative_cutoff: f64) -> Result<Self> {
        Ok(Self { settings: Settings::new(minimum_cutoff, beta, derivative_cutoff)?, last: None })
    }
}

impl Step<Quaternion> for RotationOneEuro {
    fn apply(&mut self, value: Quaternion, time: Timestamp) -> Quaternion {
        let Some(new) = Rotation::new(value) else { return value };
        let (mut result, mut speed) = (new, [0.0; 3]);
        if let Some(last) = self.last {
            let Some(seconds) = last.seconds(time) else { return last.value.into() };
            let turn = last.value.inverse().then_inner(new).to_vector();
            let speed_part = self.settings.speed_part(seconds);
            for ((speed, last), turn) in speed.iter_mut().zip(last.speed).zip(turn) {
                *speed = last + speed_part * (turn / seconds - last);
            }
            let length = speed.iter().map(|v| v * v).sum::<f64>().sqrt();
            let part = self.settings.value_part(seconds, length);
            result = last.value.then_inner(Rotation::from_vector(turn.map(|v| v * part)));
        }
        self.last = Some(Last { value: result, speed, time });
        result.into()
    }
    fn reset(&mut self) {
        self.last = None;
    }
}
