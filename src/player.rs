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
    pub move_ground: Movement,
    pub move_air: Movement,
    pub move_air_turning: Option<Movement>,
    // Speed-gated second air regime (Deadlock).  None = single air regime.
    pub move_air_fast: Option<Movement>,
    // Speed threshold at which move_air_fast activates.
    // 450 u/s is stated on the Deadlock wiki air-strafing page; no cvar for it
    // was found in the cvarlist dump — likely a hardcoded engine constant.
    pub air_control_threshold: f32,
    // Passive per-tick horizontal speed decay while airborne.
    // citadel_air_drag_min = 0.2; treated here as a flat multiplicative
    // constant.  Exact formula unknown (may be speed-scaled between a min/max).
    pub air_drag: f32,
    // Multiplier offset applied to gravity (0.0 = no change).
    // Deadlock wiki description: "modifies how gravity acceleration affects the player".
    pub gravity_scale: f32,
    // Wishspeed cap multiplier offset (0.0 = no change).
    // Per-hero / per-item stat; structural guess — scales move_air / move_air_fast
    // caps, analogous to how gravity_scale scales gravity.  Formula unconfirmed.
    // TODO: double jump lateral impulse — magnitude unknown, not implemented.
    pub air_control_pct: f32,
}

impl Kinematics {
    pub fn effective_movement(&self, is_grounded: bool, is_turning: bool, speed: f32) -> Movement {
        if is_grounded {
            return self.move_ground;
        }
        // Speed-gated air control (Deadlock): two regimes based on horizontal speed.
        if let Some(fast) = self.move_air_fast {
            let slow_max = self.move_air.max_speed * (1.0 + self.air_control_pct);
            let fast_max = fast.max_speed * (1.0 + self.air_control_pct);
            return if speed >= self.air_control_threshold {
                Movement { max_speed: fast_max, accel: 10.0 * fast_max }
            } else {
                Movement { max_speed: slow_max, accel: 10.0 * slow_max }
            };
        }
        // Key-gated air control (Hybrid: pure A/D keys with no W/S).
        if is_turning {
            if let Some(move_air_turning) = self.move_air_turning {
                return move_air_turning;
            }
        }
        self.move_air
    }

    pub fn sim(&self,
        vel: &mut Vector3<f32>,
        dt: f32,
        wish_dir: Vector2<f32>,
        mut is_grounded: bool,
        is_jumping: bool,
        is_turning: bool)
    {
        if is_grounded && is_jumping {
            vel.z += self.jump_impulse;
            is_grounded = false;
        }

        if is_grounded {
            self.friction.sim(vel, dt);
        }

        let speed = vel.xy().magnitude();
        self.effective_movement(is_grounded, is_turning, speed).sim(vel, dt, wish_dir);

        // Passive air drag — separate from the wishdir-projection deceleration
        // already produced by the Movement formula above.
        if !is_grounded && self.air_drag > 0.0 {
            let xy_speed = vel.xy().magnitude();
            if xy_speed > 0.0 {
                let new_speed = (xy_speed - xy_speed * self.air_drag * dt).max(0.0);
                vel.x *= new_speed / xy_speed;
                vel.y *= new_speed / xy_speed;
            }
        }

        vel.z -= self.gravity * (1.0 + self.gravity_scale) * dt;
    }
}

pub const MOVE_VQ3_LIKE: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{
        stall_speed: 100.0,
        friction: 6.0,
    },
    move_ground: Movement{
        max_speed: 320.0,
        accel: 10.0 * 320.0,
    },
    move_air: Movement{
        max_speed: 320.0,
        accel: 1.0 * 320.0,
    },
    move_air_turning: None,
    move_air_fast: None,
    air_control_threshold: 450.0,
    air_drag: 0.0,
    gravity_scale: 0.0,
    air_control_pct: 0.0,
};

pub const MOVE_QW_LIKE: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{
        stall_speed: 100.0,
        friction: 6.0,
    },
    move_ground: Movement{
        max_speed: 320.0,
        accel: 10.0 * 320.0,
    },
    move_air: Movement{
        max_speed: 30.0,
        accel: 10.0 * 320.0,
    },
    move_air_turning: None,
    move_air_fast: None,
    air_control_threshold: 450.0,
    air_drag: 0.0,
    gravity_scale: 0.0,
    air_control_pct: 0.0,
};

pub const MOVE_HYBRID: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{
        stall_speed: 100.0,
        friction: 6.0,
    },
    move_ground: Movement{
        max_speed: 320.0,
        accel: 10.0 * 320.0,
    },
    move_air: Movement{
        max_speed: 320.0,
        accel: 1.0 * 320.0,
    },
    move_air_turning: Some(Movement{
        max_speed: 35.0,
        accel: 2100.0,
    }),
    move_air_fast: None,
    air_control_threshold: 450.0,
    air_drag: 0.0,
    gravity_scale: 0.0,
    air_control_pct: 0.0,
};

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
pub const MOVE_DEADLOCK_LIKE: Kinematics = Kinematics{
    gravity: 800.0,
    jump_impulse: 270.0,
    friction: Friction{
        stall_speed: 100.0,
        friction: 4.0,
    },
    // 550 u/s ≈ 13.97 m/s placeholder; change to your hero's confirmed move speed.
    move_ground: Movement{
        max_speed: 550.0,
        accel: 10.0 * 550.0,
    },
    // Slow regime (below 450 u/s): citadel_aircontrol_speed_slow = 80.
    move_air: Movement{
        max_speed: 80.0,
        accel: 10.0 * 80.0,
    },
    move_air_turning: None,
    // Fast regime (at/above 450 u/s): citadel_aircontrol_speed_fast = 50.
    move_air_fast: Some(Movement{
        max_speed: 50.0,
        accel: 10.0 * 50.0,
    }),
    air_control_threshold: 450.0,
    air_drag: 0.2,
    gravity_scale: 0.0,
    air_control_pct: 0.0,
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
        self.pos.z < JUMP_GROUND_DIST && self.vel.z < 0.001
    }

    pub fn sim_kinematics(&mut self,
        kinematics: &Kinematics,
        dt: f32,
        wish_dir: Vector2<f32>,
        is_jumping: bool,
        is_turning: bool)
    {
        let is_grounded = self.is_grounded();

        kinematics.sim(&mut self.vel, dt, wish_dir, is_grounded, is_jumping, is_turning);

        self.pos += self.vel * dt;

        if self.pos.z < 0.0 {
            self.pos.z = 0.0;
            if self.vel.z < 0.0 {
                self.vel.z = 0.0;
            }
        }
    }
}