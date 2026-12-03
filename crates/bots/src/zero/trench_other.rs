//! Translated from zero's other Trench Wars behaviours (plushmonkey, MIT
//! licence; see THIRD_PARTY_NOTICES.md): `zones/trenchwars/solo/`
//! `SoloBehavior.cpp/.h`, `SoloWarbirdBehavior.cpp`,
//! `zones/trenchwars/team/TeamBehavior.cpp/.h` and
//! `zones/trenchwars/turret/` `TurretBehavior.cpp/.h`,
//! `TurretBomberBehavior.cpp`, `TurretCarrierBehavior.cpp`,
//! `TurretGunnerBehavior.cpp`.

use super::basing::SPAWN_EXECUTE_COOLDOWN_KEY;
use super::behavior::ExecuteResult::*;
use super::behavior::*;
use super::map::SAFE;
use super::math::*;
use super::nodes::*;

fn in_fr(key: &'static str) -> Node {
    n(super::basing::InFlagroomNode(key))
}

fn waypoints_middle() -> Vec<Vector2f> {
    vec![v2(435.0, 425.0), v2(589.0, 425.0), v2(512.0, 512.0)]
}

/// The tail all these trees share: follow the waypoints, else warp out.
fn waypoints_then_warp() -> Vec<Node> {
    vec![
        seq(vec![
            n(WaypointNode(
                "waypoints",
                "waypoint_index",
                "waypoint_position",
                15.0,
            )),
            sel(vec![
                seq(vec![
                    n(ShipTraverseQueryNode("waypoint_position")),
                    n(FaceNode("waypoint_position")),
                    n(ArriveNode("waypoint_position", 1.25)),
                ]),
                seq(vec![go_to("waypoint_position")]),
            ]),
        ]),
        seq(vec![n(WarpNode)]),
    ]
}

fn request_ship_and_cooldown() -> Vec<Node> {
    vec![
        seq(vec![
            inv(n(ShipQueryKey("request_ship"))),
            n(ShipRequestKey("request_ship")),
        ]),
        seq(vec![inv(n(TimerExpiredNode(SPAWN_EXECUTE_COOLDOWN_KEY)))]),
    ]
}

// ===================================================== SoloWarbirdBehavior

mod solo_warbird {
    use super::*;
    pub const FAR_ENEMY_DISTANCE: f32 = 35.0;

    fn defensive_tree() -> Node {
        const DANGER_DISTANCE: f32 = 4.0;
        seq(vec![
            succ(seq(vec![
                incoming_damage(DANGER_DISTANCE, "incoming_damage"),
                n(PlayerCurrentEnergyQueryNode("self_energy")),
            ])),
            succ(seq(vec![
                // Warp when about to die.
                scalar_threshold_key("incoming_damage", "self_energy"),
                n(InputActionNode(InputAction::Warp)),
            ])),
            n(DodgeIncomingDamage(0.6, 35.0, 0.0)),
            // Dodging: burn to get away.
            n(InputActionNode(InputAction::Afterburner)),
        ])
    }

    fn chase_tree() -> Node {
        seq(vec![
            succ(seq(vec![
                distance_threshold("nearest_target_position", FAR_ENEMY_DISTANCE),
                n(super::super::basing::AfterburnerThresholdNode::default()),
            ])),
            seq(vec![
                inv(n(ShipTraverseQueryNode("nearest_target_position"))),
                go_to("nearest_target_position"),
                n(RenderPathNode),
            ]),
        ])
    }

    /// `AvoidEnemyAimshotNode(enemy_key)`: step out of the line of the
    /// enemy's guns.
    pub struct AvoidEnemyAimshotNode(pub &'static str);
    impl BehaviorNode for AvoidEnemyAimshotNode {
        fn execute(&mut self, ctx: &mut ExecuteContext) -> R {
            let Some(s) = ctx.self_player() else {
                return Failure;
            };
            if s.ship >= SPECTATOR {
                return Failure;
            }
            let Some(Some(e)) = ctx.bb_player(self.0) else {
                return Failure;
            };
            if e.ship >= SPECTATOR {
                return Failure;
            }
            let speed = weapon_speed(ctx, e.ship, WeaponType::Bullet);
            let shot_velocity = e.velocity + e.heading() * speed;
            let ray = Ray::new(e.position, normalize(shot_velocity));
            const RADIUS_MULTIPLIER: f32 = 1.75;
            let r = ctx.ship_settings(s.ship).radius_pixels() as f32 / 16.0 * RADIUS_MULTIPLIER;
            let collider = Rectangle::new(s.position - v2(r, r), s.position + v2(r, r));
            let (hit, dist) = ray_rect_intersect(ray.origin, ray.direction, collider);
            if !hit {
                return Failure;
            }
            let hit_position = ray.origin + ray.direction * dist;
            let mut away = perpendicular(ray.direction);
            let dot = normalize(s.position - hit_position).dot(perpendicular(ray.direction));
            if dot < 0.0 {
                away = -away;
            }
            let movement = normalize(away + ray.direction);
            let target = s.position + movement * 10.0;
            let Some(me) = ctx.me_steer() else {
                return Failure;
            };
            ctx.bot.steering.seek(&me, target);
            Success
        }
    }

    fn aim_tree() -> Node {
        const BULLET_ENERGY_COST: f32 = 0.9;
        const DODGE_FACE_ENERGY_THRESHOLD: f32 = 0.65;
        const DODGE_ENEMY_AIMSHOT_ENERGY_THRESHOLD: f32 = 0.65;
        const NEAR_DISTANCE: f32 = 20.0;
        seq(vec![
            position_query("self_position"),
            n(SelfEnergyQueryNode("self_energy")),
            n(AimNode(WeaponType::Bullet, "nearest_target", "aimshot")),
            succ(seq(vec![
                // Main movement.
                n(VectorNode("aimshot", "face_position")),
                sel(vec![
                    seq(vec![
                        // More energy than the target: rush in close.
                        n(PlayerEnergyQueryNode(
                            "nearest_target",
                            "nearest_target_energy",
                        )),
                        scalar_threshold_key("self_energy", "nearest_target_energy"),
                        n(SeekNode("aimshot", 5.0, DistanceResolve::Zero)),
                    ]),
                    seq(vec![
                        // Enemy very close: burn away.
                        inv(distance_threshold("nearest_target_position", NEAR_DISTANCE)),
                        n(BlackboardEraseNode("face_position")),
                        sel(vec![
                            seq(vec![
                                inv(n(PlayerEnergyPercentThresholdNode(
                                    DODGE_ENEMY_AIMSHOT_ENERGY_THRESHOLD,
                                ))),
                                n(InputActionNode(InputAction::Afterburner)),
                                n(AvoidEnemyAimshotNode("nearest_target")),
                            ]),
                            n(SeekKeyNode(
                                "nearest_target_position",
                                "leash_distance",
                                DistanceResolve::Dynamic,
                            )),
                        ]),
                    ]),
                    n(SeekKeyNode(
                        "nearest_target_position",
                        "leash_distance",
                        DistanceResolve::Dynamic,
                    )),
                ]),
            ])),
            succ(seq(vec![
                // Shoot.
                inv(n(TileQueryNode(SAFE))),
                n(PlayerEnergyPercentThresholdNode(BULLET_ENERGY_COST)),
                n(VectorSubtractNode(
                    "aimshot",
                    "self_position",
                    "target_direction",
                    true,
                )),
                n(ShotVelocityQueryNode(
                    WeaponType::Bullet,
                    "bullet_fire_velocity",
                )),
                n(RayNode(
                    "self_position",
                    "bullet_fire_velocity",
                    "bullet_fire_ray",
                )),
                n(DynamicPlayerBoundingBoxQueryNode(
                    "nearest_target",
                    "target_bounds",
                    3.0,
                )),
                n(MoveRectangleNode(
                    "target_bounds",
                    "aimshot",
                    "target_bounds",
                )),
                n(RayRectangleInterceptNode(
                    "bullet_fire_ray",
                    "target_bounds",
                )),
                n(InputActionNode(InputAction::Bullet)),
            ])),
            succ(seq(vec![
                // Face away to dodge while energy comes back.
                inv(n(PlayerEnergyPercentThresholdNode(
                    DODGE_FACE_ENERGY_THRESHOLD,
                ))),
                n(PerpendicularNode(
                    "nearest_target_position",
                    "self_position",
                    "away_dir",
                    true,
                )),
                n(VectorSubtractNode(
                    "nearest_target_position",
                    "self_position",
                    "target_direction",
                    true,
                )),
                n(VectorAddNode(
                    "away_dir",
                    "target_direction",
                    "away_dir",
                    true,
                )),
                n(VectorAddNode(
                    "self_position",
                    "away_dir",
                    "away_pos",
                    false,
                )),
                n(VectorNode("away_pos", "face_position")),
            ])),
            succ(seq(vec![
                n(BlackboardSetQueryNode("face_position")),
                n(RotationThresholdSetNode(0.35)),
                n(FaceNode("face_position")),
                n(BlackboardEraseNode("face_position")),
            ])),
        ])
    }

    /// `CreateSoloWarbirdTree`.
    pub fn tree() -> Node {
        sel(vec![
            defensive_tree(),
            seq(vec![
                position_query("self_position"),
                n(NearestTargetNode("nearest_target", true)),
                player_position_query("nearest_target", "nearest_target_position"),
                inv(in_fr("nearest_target_position")),
                sel(vec![chase_tree(), aim_tree()]),
            ]),
        ])
    }
}

/// The eight ships, each running `f()`'s tree.
fn per_ship(f: fn() -> Node) -> Vec<Node> {
    // The eight ships and the Nightwasp (8).
    (0..9u8)
        .map(|s| seq(vec![n(ShipQueryNode(s)), f()]))
        .collect()
}

// ============================================================== SoloBehavior

/// `SoloBehavior::OnInitialize`, less its Warbird request: the owner's
/// ruling (2026-12-03) is that a solo bot keeps the ship the menu gives
/// it.
pub fn solo_initialize(ctx: &mut ExecuteContext) {
    ctx.bb.set("leash_distance", 30.0f32);
    ctx.bb.set("waypoints", waypoints_middle());
}

/// `SoloBehavior::CreateTree`, less its move to a random private
/// frequency when sharing one (zero: `PlayerFrequencyCountQueryNode` >= 2
/// -> `RandomNode(100, 9000)` -> `PlayerChangeFrequencyNode`, every 3 s at
/// full energy): the owner's ruling (2026-12-03) is that a solo bot keeps
/// the frequency the menu gives it. In zero the Warbird request knocked a
/// riding bot off its carrier; keeping the ship, the bot detaches instead.
pub fn solo_tree() -> Node {
    let mut v = request_ship_and_cooldown();
    v.push(seq(vec![
        n(AttachedQueryNode(None)),
        n(TimerExpiredNode("attach_cooldown")),
        n(DetachNode),
        n(TimerSetNode("attach_cooldown", 100)),
    ]));
    v.push(seq(vec![n(ShipQueryNode(SPECTATOR))]));
    v.extend(per_ship(solo_warbird::tree));
    v.extend(waypoints_then_warp());
    sel(v)
}

// ============================================================== TeamBehavior

/// `TeamBehavior::OnInitialize` (zero's config `TrenchWars:Freq` isn't
/// there, so a random frequency 100-9997).
pub fn team_initialize(ctx: &mut ExecuteContext) {
    ctx.bb.set("request_ship", 0i32);
    ctx.bb.set("leash_distance", 30.0f32);
    ctx.bb.set("waypoints", waypoints_middle());
    let f = (ctx.rng.next() % 9898) as u16 + 100;
    ctx.bb.set("request_freq", f);
}

/// `TeamBehavior::CreateTree`.
pub fn team_tree() -> Node {
    let mut v = request_ship_and_cooldown();
    v.push(seq(vec![
        // Join the asked-for frequency.
        n(PlayerFrequencyQueryNode("self_freq")),
        inv(n(EqualityU16("self_freq", "request_freq"))),
        n(TimerExpiredNode("next_freq_change_tick")),
        n(TimerSetNode("next_freq_change_tick", 300)),
        n(PlayerChangeFrequencyNode("request_freq")),
    ]));
    v.push(seq(vec![n(ShipQueryNode(SPECTATOR))]));
    v.extend(per_ship(solo_warbird::tree));
    v.extend(waypoints_then_warp());
    sel(v)
}

// ============================================================ TurretBehavior

mod turret {
    use super::*;

    // ------------------------------------------------- TurretBomberBehavior

    /// zero's own `CreateTurretBomberBehavior` aim (never reached in zero;
    /// replaced by [`bomber_fight_tree`]).
    #[allow(dead_code)]
    fn bomber_aim_tree() -> Node {
        const CLOSE_BOMB_DISTANCE: f32 = 15.0;
        seq(vec![
            position_query("self_position"),
            n(SelfEnergyQueryNode("self_energy")),
            n(AimNode(WeaponType::Bomb, "nearest_target", "aimshot")),
            n(FaceNode("aimshot")),
            sel(vec![
                seq(vec![
                    // Bullets when very close.
                    inv(distance_threshold(
                        "nearest_target_position",
                        CLOSE_BOMB_DISTANCE,
                    )),
                    inv(n(TileQueryNode(SAFE))),
                    n(VectorSubtractNode(
                        "aimshot",
                        "self_position",
                        "target_direction",
                        true,
                    )),
                    n(ShotVelocityQueryNode(
                        WeaponType::Bullet,
                        "bullet_fire_velocity",
                    )),
                    n(RayNode(
                        "self_position",
                        "bullet_fire_velocity",
                        "bullet_fire_ray",
                    )),
                    n(PlayerBoundingBoxQueryNode(
                        "nearest_target",
                        "target_bounds",
                        3.0,
                    )),
                    n(MoveRectangleNode(
                        "target_bounds",
                        "aimshot",
                        "target_bounds",
                    )),
                    n(RayRectangleInterceptNode(
                        "bullet_fire_ray",
                        "target_bounds",
                    )),
                    n(InputActionNode(InputAction::Bullet)),
                ]),
                succ(seq(vec![
                    // A bomb otherwise.
                    inv(n(TileQueryNode(SAFE))),
                    n(VectorSubtractNode(
                        "aimshot",
                        "self_position",
                        "target_direction",
                        true,
                    )),
                    n(ShotVelocityQueryNode(
                        WeaponType::Bomb,
                        "bomb_fire_velocity",
                    )),
                    n(RayNode(
                        "self_position",
                        "bomb_fire_velocity",
                        "bomb_fire_ray",
                    )),
                    n(PlayerBoundingBoxQueryNode(
                        "nearest_target",
                        "target_bounds",
                        3.0,
                    )),
                    n(MoveRectangleNode(
                        "target_bounds",
                        "aimshot",
                        "target_bounds",
                    )),
                    n(RayRectangleInterceptNode("bomb_fire_ray", "target_bounds")),
                    n(InputActionNode(InputAction::Bomb)),
                ])),
            ]),
        ])
    }

    /// The bomber turret's fighting, rewritten (owner, 2026-12-03: zero's
    /// Javelin, Leviathan and Shark turrets never fought; they should fire
    /// bullets and bombs when appropriate while riding a Terrier).
    /// - A bomb when zero's own bomb-path check (the basing Javelin's
    ///   `BombRectCollideQuery`, walls and bounces included) says it hits.
    /// - Otherwise a bullet, aimed with bullet lead as zero's gunner, when
    ///   its line meets the enemy.
    /// - Faces the bomb's aim point when the enemy is over 15 tiles away
    ///   (zero's `CLOSE_BOMB_DISTANCE`), the bullet's when closer.
    ///   Nothing from a safe zone.
    fn bomber_fight_tree() -> Node {
        const CLOSE_BOMB_DISTANCE: f32 = 15.0;
        seq(vec![
            position_query("self_position"),
            n(SelfEnergyQueryNode("self_energy")),
            n(AimNode(WeaponType::Bomb, "nearest_target", "bomb_aimshot")),
            n(AimNode(WeaponType::Bullet, "nearest_target", "aimshot")),
            sel(vec![
                seq(vec![
                    inv(distance_threshold(
                        "nearest_target_position",
                        CLOSE_BOMB_DISTANCE,
                    )),
                    n(FaceNode("aimshot")),
                ]),
                n(FaceNode("bomb_aimshot")),
            ]),
            succ(sel(vec![
                super::super::basing::jav::bomb_shoot_tree("nearest_target"),
                seq(vec![
                    inv(n(TileQueryNode(SAFE))),
                    n(VectorSubtractNode(
                        "aimshot",
                        "self_position",
                        "target_direction",
                        true,
                    )),
                    n(ShotVelocityQueryNode(
                        WeaponType::Bullet,
                        "bullet_fire_velocity",
                    )),
                    n(RayNode(
                        "self_position",
                        "bullet_fire_velocity",
                        "bullet_fire_ray",
                    )),
                    n(PlayerBoundingBoxQueryNode(
                        "nearest_target",
                        "target_bounds",
                        3.0,
                    )),
                    n(MoveRectangleNode(
                        "target_bounds",
                        "aimshot",
                        "target_bounds",
                    )),
                    n(RayRectangleInterceptNode(
                        "bullet_fire_ray",
                        "target_bounds",
                    )),
                    n(InputActionNode(InputAction::Bullet)),
                ]),
            ])),
        ])
    }

    /// `CreateTurretBomberBehavior`, rewritten (owner, 2026-12-03): zero's
    /// first branch was an empty "Attach" sequence that always succeeded,
    /// so its fighting branch (`bomber_aim_tree`, kept below for the
    /// record) was never reached. Now the bomber fights (see
    /// [`bomber_fight_tree`]).
    pub fn bomber() -> Node {
        sel(vec![seq(vec![
            position_query("self_position"),
            n(NearestTargetNode("nearest_target", true)),
            player_position_query("nearest_target", "nearest_target_position"),
            sel(vec![bomber_fight_tree()]),
        ])])
    }

    // ------------------------------------------------ TurretCarrierBehavior

    const FAR_ENEMY_DISTANCE: f32 = 35.0;

    fn carrier_defensive_tree() -> Node {
        const DANGER_DISTANCE: f32 = 4.0;
        seq(vec![
            succ(seq(vec![
                incoming_damage(DANGER_DISTANCE, "incoming_damage"),
                n(PlayerCurrentEnergyQueryNode("self_energy")),
            ])),
            succ(seq(vec![
                scalar_threshold_key("incoming_damage", "self_energy"),
                n(InputActionNode(InputAction::Warp)),
            ])),
            // zero's default minimum force: 2.
            n(DodgeIncomingDamage(0.1, 35.0, 2.0)),
            n(InputActionNode(InputAction::Afterburner)),
        ])
    }

    fn carrier_chase_tree() -> Node {
        seq(vec![
            succ(seq(vec![
                distance_threshold("nearest_target_position", FAR_ENEMY_DISTANCE),
                n(super::super::basing::AfterburnerThresholdNode::default()),
            ])),
            seq(vec![
                inv(n(ShipTraverseQueryNode("nearest_target_position"))),
                go_to("nearest_target_position"),
            ]),
        ])
    }

    fn carrier_aim_tree() -> Node {
        const BULLET_ENERGY_COST: f32 = 0.9;
        seq(vec![
            position_query("self_position"),
            n(SelfEnergyQueryNode("self_energy")),
            n(AimNode(WeaponType::Bullet, "nearest_target", "aimshot")),
            succ(seq(vec![
                n(VectorNode("aimshot", "face_position")),
                sel(vec![n(SeekKeyNode(
                    "nearest_target_position",
                    "leash_distance",
                    DistanceResolve::Dynamic,
                ))]),
            ])),
            succ(seq(vec![
                inv(n(TileQueryNode(SAFE))),
                n(PlayerEnergyPercentThresholdNode(BULLET_ENERGY_COST)),
                n(VectorSubtractNode(
                    "aimshot",
                    "self_position",
                    "target_direction",
                    true,
                )),
                n(ShotVelocityQueryNode(
                    WeaponType::Bullet,
                    "bullet_fire_velocity",
                )),
                n(RayNode(
                    "self_position",
                    "bullet_fire_velocity",
                    "bullet_fire_ray",
                )),
                n(DynamicPlayerBoundingBoxQueryNode(
                    "nearest_target",
                    "target_bounds",
                    3.0,
                )),
                n(MoveRectangleNode(
                    "target_bounds",
                    "aimshot",
                    "target_bounds",
                )),
                n(RayRectangleInterceptNode(
                    "bullet_fire_ray",
                    "target_bounds",
                )),
                n(InputActionNode(InputAction::Bullet)),
            ])),
            succ(seq(vec![
                n(ShipWeaponCooldownQueryNode(WeaponType::Bomb)),
                n(PerpendicularNode(
                    "nearest_target_position",
                    "self_position",
                    "away_dir",
                    true,
                )),
                n(VectorSubtractNode(
                    "nearest_target_position",
                    "self_position",
                    "target_direction",
                    true,
                )),
                n(VectorAddNode(
                    "away_dir",
                    "target_direction",
                    "away_dir",
                    true,
                )),
                n(VectorAddNode(
                    "self_position",
                    "away_dir",
                    "away_pos",
                    false,
                )),
                n(VectorNode("away_pos", "face_position")),
            ])),
            succ(seq(vec![
                n(BlackboardSetQueryNode("face_position")),
                n(RotationThresholdSetNode(0.35)),
                n(FaceNode("face_position")),
                n(BlackboardEraseNode("face_position")),
            ])),
        ])
    }

    /// `CreateTurretCarrierBehavior`.
    pub fn carrier() -> Node {
        sel(vec![
            carrier_defensive_tree(),
            seq(vec![
                position_query("self_position"),
                n(NearestTargetNode("nearest_target", true)),
                player_position_query("nearest_target", "nearest_target_position"),
                inv(in_fr("nearest_target_position")),
                sel(vec![carrier_chase_tree(), carrier_aim_tree()]),
            ]),
        ])
    }

    // ------------------------------------------------- TurretGunnerBehavior

    fn gunner_aim_tree() -> Node {
        seq(vec![
            position_query("self_position"),
            n(SelfEnergyQueryNode("self_energy")),
            n(AimNode(WeaponType::Bullet, "nearest_target", "aimshot")),
            n(FaceNode("aimshot")),
            succ(seq(vec![
                inv(n(TileQueryNode(SAFE))),
                n(VectorSubtractNode(
                    "aimshot",
                    "self_position",
                    "target_direction",
                    true,
                )),
                n(ShotVelocityQueryNode(
                    WeaponType::Bullet,
                    "bullet_fire_velocity",
                )),
                n(RayNode(
                    "self_position",
                    "bullet_fire_velocity",
                    "bullet_fire_ray",
                )),
                n(PlayerBoundingBoxQueryNode(
                    "nearest_target",
                    "target_bounds",
                    3.0,
                )),
                n(MoveRectangleNode(
                    "target_bounds",
                    "aimshot",
                    "target_bounds",
                )),
                n(RayRectangleInterceptNode(
                    "bullet_fire_ray",
                    "target_bounds",
                )),
                n(InputActionNode(InputAction::Bullet)),
            ])),
        ])
    }

    /// `CreateTurretGunnerBehavior`.
    pub fn gunner() -> Node {
        sel(vec![seq(vec![
            position_query("self_position"),
            n(NearestTargetNode("nearest_target", true)),
            player_position_query("nearest_target", "nearest_target_position"),
            sel(vec![gunner_aim_tree()]),
        ])])
    }
}

/// `TurretBehavior::OnInitialize` (keeps the asked-for ship).
pub fn turret_initialize(ctx: &mut ExecuteContext) {
    ctx.bb.set("leash_distance", 30.0f32);
    ctx.bb.set("waypoints", waypoints_middle());
}

/// The attach step of the turret tree: Success while waiting for full
/// energy or once attached.
fn turret_attach() -> Node {
    seq(vec![
        inv(n(ShipQueryNode(4))),
        inv(n(AttachedQueryNode(None))),
        sel(vec![
            inv(n(PlayerEnergyPercentThresholdNode(1.0))),
            seq(vec![
                n(TimerExpiredNode("attach_cooldown")),
                n(super::basing::BestAttachQueryNode(
                    false,
                    "best_attach_player",
                )),
                n(PlayerEnergyQueryNode(
                    "best_attach_player",
                    "best_attach_player_energy",
                )),
                scalar_threshold("best_attach_player_energy", 0.0),
                n(AttachNode("best_attach_player")),
                n(TimerSetNode("attach_cooldown", 100)),
            ]),
        ]),
    ])
}

/// `TurretBehavior::CreateTree`.
pub fn turret_tree() -> Node {
    let mut v = request_ship_and_cooldown();
    v.push(turret_attach());
    v.push(seq(vec![n(ShipQueryNode(SPECTATOR))]));
    let trees: [fn() -> Node; 9] = [
        turret::gunner,
        turret::bomber,
        turret::gunner,
        turret::bomber,
        turret::carrier,
        turret::gunner,
        turret::gunner,
        turret::bomber,
        // The Nightwasp (Spider's settings) is a gunner, as the Spider.
        turret::gunner,
    ];
    for (s, f) in trees.iter().enumerate() {
        v.push(seq(vec![n(ShipQueryNode(s as u8)), f()]));
    }
    v.extend(waypoints_then_warp());
    sel(v)
}
