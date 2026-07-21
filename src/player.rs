/*
 * Copyright 2019 Michael Lodato <zvxryb@gmail.com>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use cgmath::prelude::*;

use cgmath::{
    Deg,
    Matrix3,
    Matrix4,
    Point3,
    Rad,
    Vector2,
    Vector3,
};

use crate::input::KeyState;

pub const PLAYER_EYELEVEL: f32 = 64.0;
pub const PLAYER_RADIUS: f32 = 16.0;
pub const JUMP_GROUND_DIST: f32 = 0.25;

pub const BASE_AIR_SLOW: f32 = 80.0;
pub const BASE_AIR_FAST: f32 = 50.0;
pub const BASE_AIR_THRESHOLD: f32 = 450.0;

#[derive(Copy, Clone)]
pub struct Friction {
    pub stall_speed: f32,
    pub friction: f32,
}

impl Friction {
    fn sim(self, vel: &mut Vector3<f32>, dt: f32) {
        let speed0 = vel.xy().magnitude();
        if speed0 > 0.0001 {
            let speed1 = (speed0 - speed0.max(self.stall_speed) * self.friction * dt).max(0.0);
            vel.x *= speed1 / speed0;
            vel.y *= speed1 / speed0;
        }
    }
}

#[derive(Copy, Clone)]
pub struct Movement {
    pub max_speed: f32,
    pub accel: f32,
}

impl Movement {
    fn sim(self, vel: &mut Vector3<f32>, dt: f32, wish_dir: Vector2<f32>) {
        let add_speed = (self.max_speed - vel.xy().dot(wish_dir)).max(0.0);
        let dv = wish_dir.extend(0.0) * (self.accel * dt).min(add_speed);
        *vel += dv;
    }
}

#[derive(Clone)]
pub struct Kinematics {
    pub gravity: f32,
    pub jump_impulse: f32,
    pub friction: Friction,
    pub ground_max_speed: f32,
    // Additive % modifier on base 10× ground accel (0.0 = no change).
    pub ground_accel_pct: f32,
    // Additive % modifier on base 10× air accel (0.0 = no change).
    pub air_accel_pct: f32,
    // Multiplier offset applied to gravity (0.0 = no change).
    pub gravity_scale: f32,
    // Wishspeed cap modifier as fraction (0.0 = no change).
    // Scales BASE_AIR_SLOW / BASE_AIR_FAST.  Formula unconfirmed.
    pub air_control_pct: f32,
}

impl Kinematics {
    pub fn effective_movement(&self, is_grounded: bool, speed: f32) -> Movement {
        if is_grounded {
            let accel = 10.0 * self.ground_max_speed * (1.0 + self.ground_accel_pct);
            return Movement { max_speed: self.ground_max_speed, accel };
        }
        let slow_max = BASE_AIR_SLOW * (1.0 + self.air_control_pct);
        let fast_max = BASE_AIR_FAST * (1.0 + self.air_control_pct);
        let accel_mult = 1.0 + self.air_accel_pct;
        if speed >= BASE_AIR_THRESHOLD {
            Movement { max_speed: fast_max, accel: 10.0 * fast_max * accel_mult }
        } else {
            Movement { max_speed: slow_max, accel: 10.0 * slow_max * accel_mult }
        }
    }

    pub fn sim(&self,
        vel: &mut Vector3<f32>,
        dt: f32,
        wish_dir: Vector2<f32>,
        mut is_grounded: bool,
        is_jumping: bool)
    {
        if is_grounded && is_jumping {
            vel.z += self.jump_impulse;
            is_grounded = false;
        }

        if is_grounded {
            self.friction.sim(vel, dt);
        }

        let speed = vel.xy().magnitude();
        self.effective_movement(is_grounded, speed).sim(vel, dt, wish_dir);

        vel.z -= self.gravity * (1.0 + self.gravity_scale) * dt;
    }
}

// Deadlock air-strafe physics (Source 2 engine).
//
// Confirmed via in-game console / cvarlist dump (high confidence):
//   sv_gravity=800, sv_accelerate=10, sv_airaccelerate=10, sv_friction=4,
//   sv_stopspeed=100, citadel_aircontrol_speed_slow=80,
//   citadel_aircontrol_speed_fast=50, citadel_air_drag_min=0.2.
//
// Estimated / unconfirmed (lower confidence, flagged below):
//   jump impulse ≈ 270 (back-solved from wiki's 45-unit jump height at gravity 800).
//   air_control_threshold = 450 u/s (wiki states this; no matching cvar found —
//   likely hardcoded in the engine).
//   ground max speed = 550 u/s placeholder — enter your hero's confirmed value.
//   citadel_min_accel_speed: ground accel scales with move speed, floored at 400;
//   exact formula unknown — modeled here as flat 10×max_speed (same as other presets).
//
// Not implemented:
//   Double-jump lateral impulse — magnitude entirely unknown.
//   Sliding — requires new player state (crouch flag, grace timer).
// 550 u/s ground speed is a placeholder; change to your hero's confirmed value.
pub const MOVE_DEADLOCK_LIKE: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{ stall_speed: 100.0, friction: 4.0 },
    ground_max_speed: 550.0,
    ground_accel_pct: 0.0,
    air_accel_pct: 0.0,
    gravity_scale: 0.0,
    air_control_pct: 0.0,
};

// Haze — confirmed ground speed (9.8 m/s × 39.37 ≈ 386 u/s).
pub const MOVE_HAZE: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{ stall_speed: 100.0, friction: 4.0 },
    ground_max_speed: 386.0,
    ground_accel_pct: 0.0,
    air_accel_pct: 0.0,
    gravity_scale: 0.0,
    air_control_pct: 0.0,
};

// Celeste — ground 307 u/s (7.8 m/s × 39.37), −25% gravity,
// Air Control +44% (base 80/50 × 1.44), sv_accelerate 11 → air_accel_pct +10%.
pub const MOVE_CELESTE: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{ stall_speed: 100.0, friction: 4.0 },
    ground_max_speed: 307.0,
    ground_accel_pct: 0.0,
    air_accel_pct: 0.10,
    gravity_scale: -0.25,
    air_control_pct: 0.44,
};

pub struct PlayerState {
    pub pos: Point3<f32>,
    pub vel: Vector3<f32>,
    pub dir: (Rad<f32>, Rad<f32>),
}

impl Default for PlayerState {
    fn default() -> Self {
        Self{
            pos: Point3::new(0.0, 0.0, 0.0),
            vel: Vector3::new(0.0, 0.0, 0.0),
            dir: (Rad(0.0), Deg(90.0).into()),
        }
    }
}

fn rotation_matrix_2dof(yaw: Rad<f32>, pitch: Rad<f32>) -> Matrix3<f32> {
    let (s0, c0) = yaw  .sin_cos();
    let (s1, c1) = pitch.sin_cos();
    Matrix3::new(
            c0,     s0, 0.0,
        -s0*c1,  c0*c1,  s1,
         s0*s1, -c0*s1,  c1)
}

impl PlayerState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn rotation_matrix(&self, add_yaw: Rad<f32>, add_pitch: Rad<f32>) -> Matrix3<f32> {
        let yaw   = (self.dir.0 + add_yaw).normalize();
        let mut pitch = self.dir.1 + add_pitch;
        if pitch < Rad::zero      () { pitch = Rad::zero      (); }
        if pitch > Rad::turn_div_2() { pitch = Rad::turn_div_2(); }
        rotation_matrix_2dof(yaw, pitch)
    }

    pub fn view_matrix(&self, dt: f32, add_yaw: Rad<f32>, add_pitch: Rad<f32>) -> Matrix4<f32> {
        let view_rot = self.rotation_matrix(add_yaw, add_pitch).transpose();
        let offset = view_rot * -(self.pos + self.vel * dt + Vector3::unit_z() * PLAYER_EYELEVEL).to_vec();
        Matrix4::from_cols(
            view_rot.x.extend(0.0),
            view_rot.y.extend(0.0),
            view_rot.z.extend(0.0),
            offset    .extend(1.0))
    }

    pub fn add_rotation(&mut self, yaw: Rad<f32>, pitch: Rad<f32>) {
        self.dir.0 = (self.dir.0 + yaw).normalize();
        self.dir.1 += pitch;
        if self.dir.1 < Rad::zero      () { self.dir.1 = Rad::zero      (); }
        if self.dir.1 > Rad::turn_div_2() { self.dir.1 = Rad::turn_div_2(); }
    }

    pub fn wish_dir(&self, key_state: KeyState, add_yaw: Rad<f32>, add_pitch: Rad<f32>) -> Vector2<f32> {
        let rotation = self.rotation_matrix(add_yaw, add_pitch);
        let up      = Vector3::<f32>::unit_z();
        let right   = rotation.x;
        let forward = up.cross(right);

        let mut wish_dir = Vector3::<f32>::zero();
        if key_state.key_w { wish_dir += forward; }
        if key_state.key_a { wish_dir -= right; }
        if key_state.key_s { wish_dir -= forward; }
        if key_state.key_d { wish_dir += right; }
        let norm = wish_dir.magnitude();
        (if norm < 0.0001 { wish_dir } else { wish_dir / norm }).xy()
    }

    pub fn is_grounded(&self) -> bool {
        self.is_grounded_at(0.0)
    }

    pub fn is_grounded_at(&self, floor_z: f32) -> bool {
        (self.pos.z - floor_z) < JUMP_GROUND_DIST && self.vel.z < 0.001
    }

    pub fn sim_kinematics(&mut self,
        kinematics: &Kinematics,
        dt: f32,
        wish_dir: Vector2<f32>,
        is_jumping: bool,
        floor_z: f32)
    {
        let is_grounded = self.is_grounded_at(floor_z);

        kinematics.sim(&mut self.vel, dt, wish_dir, is_grounded, is_jumping);

        self.pos += self.vel * dt;

        if self.pos.z < floor_z {
            self.pos.z = floor_z;
            if self.vel.z < 0.0 {
                self.vel.z = 0.0;
            }
        }
    }
}