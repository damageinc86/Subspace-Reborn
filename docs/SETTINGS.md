# Settings inventory

Every setting name found in the reference `.cfg` files in `testdata/`
(`svs.cfg` and the five 1990s CD `SERVER.CFG` files), with the milestone
that will need it. Generated from the files; regenerate when more arrive.
"CD" = present in the 1990s CD files; "SVS only" = added later.
Values shows the distinct values seen across the six files.

## [PrizeWeight]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `QuickCharge` | CD + SVS | 70, 80 |
| `Energy` | CD + SVS | 70, 90 |
| `Rotation` | CD + SVS | 50, 60 |
| `Stealth` | CD + SVS | 30, 40 |
| `Cloak` | CD + SVS | 20, 30 |
| `AntiWarp` | CD + SVS | 10, 20 |
| `XRadar` | CD + SVS | 20 |
| `Warp` | CD + SVS | 20, 40 |
| `Gun` | CD + SVS | 60 |
| `Bomb` | CD + SVS | 50, 60 |
| `BouncingBullets` | CD + SVS | 30, 40 |
| `Thruster` | CD + SVS | 70, 80 |
| `TopSpeed` | CD + SVS | 70 |
| `Recharge` | CD + SVS | 60 |
| `MultiFire` | CD + SVS | 30 |
| `Proximity` | CD + SVS | 30, 40 |
| `Glue` | CD + SVS | 10, 20 |
| `AllWeapons` | CD + SVS | 10 |
| `Shields` | CD + SVS | 10 |
| `Shrapnel` | CD + SVS | 40, 60 |
| `Repel` | CD + SVS | 30, 40 |
| `Burst` | CD + SVS | 0, 1, 10, 30 |
| `Decoy` | CD + SVS | 10, 20 |
| `Thor` | CD + SVS | 20, 30 |
| `Portal` | CD + SVS | 3, 30 |
| `Brick` | CD + SVS | 2, 10 |
| `Rocket` | CD + SVS | 10 |
| `MultiPrize` | CD + SVS | 2, 20 |

## [Ship] (each of the 8 ship sections)  (milestone 1 (movement keys) / 4 (weapons, energy, items) / 6 (editor))

| Key | Where | Values seen |
|---|---|---|
| `SuperTime` | CD + SVS | 6000 |
| `ShieldsTime` | CD + SVS | 4000 |
| `Gravity` | CD + SVS | 1500 |
| `GravityTopSpeed` | CD + SVS | 100 |
| `BulletFireEnergy` | CD + SVS | 20 |
| `MultiFireEnergy` | CD + SVS | 30 |
| `BombFireEnergy` | CD + SVS | 300 |
| `BombFireEnergyUpgrade` | CD + SVS | 50 |
| `LandmineFireEnergy` | CD + SVS | 270, 300 |
| `LandmineFireEnergyUpgrade` | CD + SVS | 150 |
| `BulletSpeed` | CD + SVS | 2000 |
| `BombSpeed` | CD + SVS | 2000 |
| `BulletFireDelay` | CD + SVS | 25, 30 |
| `MultiFireDelay` | CD + SVS | 50 |
| `BombFireDelay` | CD + SVS | 150 |
| `LandmineFireDelay` | CD + SVS | 125 |
| `MultiFireAngle` | CD + SVS | 500 |
| `CloakEnergy` | CD + SVS | 100, 300 |
| `StealthEnergy` | CD + SVS | 300, 333 |
| `AntiWarpEnergy` | CD + SVS | 100 |
| `XRadarEnergy` | CD + SVS | 250 |
| `MaximumRotation` | CD + SVS | 230, 280, 300 |
| `MaximumThrust` | CD + SVS | 17, 19 |
| `MaximumSpeed` | CD + SVS | 3250, 3750 |
| `MaximumRecharge` | CD + SVS | 1150 |
| `MaximumEnergy` | CD + SVS | 1700, 1750 |
| `InitialRotation` | CD + SVS | 200, 210 |
| `InitialThrust` | CD + SVS | 15, 16 |
| `InitialSpeed` | CD + SVS | 2010, 2200 |
| `InitialRecharge` | CD + SVS | 400, 500 |
| `InitialEnergy` | CD + SVS | 1000 |
| `UpgradeRotation` | CD + SVS | 40 |
| `UpgradeThrust` | CD + SVS | 2 |
| `UpgradeSpeed` | CD + SVS | 250 |
| `UpgradeRecharge` | CD + SVS | 166 |
| `UpgradeEnergy` | CD + SVS | 100 |
| `AfterburnerEnergy` | CD + SVS | 1200 |
| `BombThrust` | CD + SVS | 400 |
| `BurstSpeed` | CD + SVS | 3000 |
| `BurstShrapnel` | CD + SVS | 24 |
| `TurretThrustPenalty` | CD + SVS | 1 |
| `TurretSpeedPenalty` | CD + SVS | 125 |
| `TurretLimit` | CD + SVS | 5 |
| `RocketTime` | CD + SVS | 1000 |
| `InitialBounty` | CD + SVS | 0, 30, 50 |
| `MaxMines` | CD + SVS | 5 |
| `RepelMax` | CD + SVS | 3 |
| `BurstMax` | CD + SVS | 3 |
| `DecoyMax` | CD + SVS | 3 |
| `ThorMax` | CD + SVS | 3 |
| `BrickMax` | CD + SVS | 3 |
| `RocketMax` | SVS only | 3 |
| `PortalMax` | CD + SVS | 3 |
| `InitialRepel` | CD + SVS | 0 |
| `InitialBurst` | CD + SVS | 0 |
| `InitialBrick` | CD + SVS | 0 |
| `InitialRocket` | CD + SVS | 0 |
| `InitialThor` | CD + SVS | 0 |
| `InitialDecoy` | CD + SVS | 0, 1 |
| `InitialPortal` | CD + SVS | 0 |
| `BombBounceCount` | CD + SVS | 0, 1 |
| `CloakStatus` | CD + SVS | 0, 1 |
| `StealthStatus` | CD + SVS | 1, 2 |
| `XRadarStatus` | CD + SVS | 1 |
| `AntiWarpStatus` | CD + SVS | 1 |
| `DamageFactor` | CD + SVS | 30 |
| `PrizeShareLimit` | CD + SVS | 100 |
| `AttachBounty` | CD + SVS | 12, 50, 80 |
| `ShrapnelMax` | CD + SVS | 0, 8 |
| `ShrapnelRate` | CD + SVS | 2 |
| `MaxGuns` | CD + SVS | 3 |
| `MaxBombs` | CD + SVS | 2, 3 |
| `InitialGuns` | CD + SVS | 1, 2 |
| `InitialBombs` | CD + SVS | 0, 1 |
| `EmpBomb` | CD + SVS | 0, 1 |
| `SeeMines` | CD + SVS | 0, 1 |
| `DoubleBarrel` | CD + SVS | 0, 1 |
| `SoccerBallFriction` | CD + SVS | 12 |
| `SoccerBallProximity` | CD + SVS | 64 |
| `SoccerThrowTime` | CD + SVS | 1200 |
| `SoccerBallSpeed` | CD + SVS | 2500 |
| `SeeBombLevel` | SVS only | 0 |
| `DisableFastShooting` | SVS only | 0 |
| `Radius` | SVS only | 0 |

## [Bullet]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `BulletDamageLevel` | CD + SVS | 200 |
| `BulletDamageUpgrade` | CD + SVS | 100 |
| `BulletAliveTime` | CD + SVS | 550 |
| `ExactDamage` | SVS only | 0 |

## [Bomb]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `BombDamageLevel` | CD + SVS | 750 |
| `BombAliveTime` | CD + SVS | 6000 |
| `BombExplodeDelay` | CD + SVS | 150 |
| `BombExplodePixels` | CD + SVS | 80 |
| `ProximityDistance` | CD + SVS | 3 |
| `JitterTime` | CD + SVS | 72 |
| `BombSafety` | CD + SVS | 1 |
| `EBombShutdownTime` | CD + SVS | 400 |
| `EBombDamagePercent` | CD + SVS | 1000 |
| `BBombDamagePercent` | CD + SVS | 1000 |

## [Mine]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `MineAliveTime` | CD + SVS | 12000 |
| `TeamMaxMines` | CD + SVS | 12 |

## [Shrapnel]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `ShrapnelSpeed` | CD + SVS | 3000 |
| `InactiveShrapDamage` | CD + SVS | 3 |
| `ShrapnelDamagePercent` | CD + SVS | 1000 |
| `Random` | CD + SVS | 1 |

## [Burst]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `BurstDamageLevel` | CD + SVS | 515 |

## [Toggle]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `AntiWarpPixels` | CD + SVS | 1000, 1500 |

## [Prize]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `MultiPrizeCount` | CD + SVS | 10 |
| `PrizeFactor` | CD + SVS | 1000, 1300, 1700, 1800 |
| `PrizeDelay` | CD + SVS | 300 |
| `PrizeHideCount` | CD + SVS | 10, 30 |
| `MinimumVirtual` | CD + SVS | 256 |
| `UpgradeVirtual` | CD + SVS | 6, 9 |
| `PrizeMaxExist` | CD + SVS | 8000 |
| `PrizeMinExist` | CD + SVS | 4000 |
| `PrizeNegativeFactor` | CD + SVS | 300 |
| `DeathPrizeTime` | CD + SVS | 800 |
| `EngineShutdownTime` | CD + SVS | 700 |
| `TakePrizeReliable` | CD + SVS | 0 |
| `S2CTakePrizeReliable` | CD + SVS | 0 |

## [Flag]  (milestone 7 (flag games))

| Key | Where | Values seen |
|---|---|---|
| `FlaggerOnRadar` | CD + SVS | 1 |
| `FlaggerKillMultiplier` | CD + SVS | 2 |
| `FlaggerGunUpgrade` | CD + SVS | 0 |
| `FlaggerBombUpgrade` | CD + SVS | 0 |
| `FlaggerFireCostPercent` | CD + SVS | 1000 |
| `FlaggerDamagePercent` | CD + SVS | 1000 |
| `FlaggerBombFireDelay` | CD + SVS | 0 |
| `FlaggerSpeedAdjustment` | CD + SVS | 0 |
| `FlaggerThrustAdjustment` | CD + SVS | 0 |
| `CarryFlags` | CD + SVS | 1 |
| `FlagDropDelay` | CD + SVS | 0, 6000 |
| `FlagDropResetReward` | CD + SVS | 0, 1 |
| `EnterGameFlaggingDelay` | CD + SVS | 3000, 6000, 12000 |
| `FlagBlankDelay` | CD + SVS | 200 |
| `NoDataFlagDropDelay` | CD + SVS | 200, 500 |
| `FlagMode` | CD + SVS | 0, 1 |
| `FlagResetDelay` | CD + SVS | 1440000 |
| `MaxFlags` | CD + SVS | 0, 8, 16 |
| `RandomFlags` | CD + SVS | 0 |
| `FlagReward` | CD + SVS | 1000, 2500 |
| `FlagRewardMode` | CD + SVS | 0, 1 |
| `FlagTerritoryRadius` | CD + SVS | 3, 8 |
| `FlagTerritoryRadiusCentroid` | CD + SVS | 0, 1024 |
| `FriendlyTransfer` | CD + SVS | 0, 1 |

## [Soccer]  (milestone 7 (powerball))

| Key | Where | Values seen |
|---|---|---|
| `BallBounce` | CD + SVS | 1 |
| `AllowBombs` | CD + SVS | 1 |
| `AllowGuns` | CD + SVS | 1 |
| `PassDelay` | CD + SVS | 20 |
| `Mode` | CD + SVS | 1 |
| `BallBlankDelay` | CD + SVS | 200 |
| `UseFlagger` | CD + SVS | 0 |
| `BallLocation` | CD + SVS | 0 |
| `DisableWallPass` | SVS only | 0 |
| `DisableBallKilling` | SVS only | 0 |
| `BallCount` | CD + SVS | 0 |
| `SendTime` | CD + SVS | 200 |
| `Reward` | CD + SVS | 1000 |
| `CapturePoints` | CD + SVS | 0 |
| `CatchMinimum` | SVS only | 12 |
| `CatchPoints` | SVS only | 0 |
| `WinBy` | SVS only | 0 |

## [Radar]  (milestone 2)

| Key | Where | Values seen |
|---|---|---|
| `RadarMode` | CD + SVS | 0 |
| `RadarNeutralSize` | CD + SVS | 128 |
| `MapZoomFactor` | CD + SVS | 10 |

## [Team]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `MaxFrequency` | CD + SVS | 9999 |
| `MaxPerTeam` | CD + SVS | 3, 6, 10 |
| `MaxPerPrivateTeam` | CD + SVS | 0 |
| `ForceEvenTeams` | CD + SVS | 0 |
| `DesiredTeams` | CD + SVS | 2 |
| `SpectatorFrequency` | CD + SVS | 8025 |

## [Kill]  (milestone 4-5 (bounty, points))

| Key | Where | Values seen |
|---|---|---|
| `MaxBonus` | CD + SVS | 0 |
| `MaxPenalty` | CD + SVS | 0 |
| `RewardBase` | CD + SVS | 0 |
| `BountyIncreaseForKill` | CD + SVS | 6 |
| `EnterDelay` | CD + SVS | 200 |
| `KillPointsPerFlag` | CD + SVS | 0 |
| `KillPointsMinimumBounty` | CD + SVS | 50 |
| `DebtKills` | CD + SVS | 0 |
| `NoRewardKillDelay` | CD + SVS | 0 |
| `BountyRewardPercent` | CD + SVS | 0, 200 |
| `FixedKillReward` | CD + SVS | -1 |
| `JackpotBountyPercent` | CD + SVS | 0 |

## [Repel]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `RepelSpeed` | CD + SVS | 5000 |
| `RepelTime` | CD + SVS | 225 |
| `RepelDistance` | CD + SVS | 512 |

## [Message]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `MessageReliable` | CD + SVS | 0 |
| `AllowAudioMessages` | CD + SVS | 0, 1 |
| `BongAllowed` | CD + SVS | 0 |
| `QuickMessageLimit` | CD + SVS | 8 |
| `MessageTeamReliable` | CD + SVS | 0, 1 |
| `MessageDistance` | CD + SVS | 17000 |

## [Wormhole]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `GravityBombs` | CD + SVS | 1 |
| `SwitchTime` | CD + SVS | 0, 1000 |

## [Latency]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `SendRoutePercent` | CD + SVS | 500 |
| `ClientSlowPacketSampleSize` | CD + SVS | 100 |
| `ClientSlowPacketTime` | CD + SVS | 40, 50 |
| `S2CNoDataKickoutDelay` | CD + SVS | 400, 500 |
| `NegativeClientSlowPacketTime` | SVS only | 0 |
| `KickOutDelay` | CD + SVS | 1000 |
| `NoFlagDelay` | CD + SVS | 90, 300 |
| `NoFlagPenalty` | CD + SVS | 1000, 3000 |
| `SlowPacketKickoutPercent` | CD + SVS | 100, 200 |
| `ClientSlowPacketKickoutPercent` | CD + SVS | 200, 500 |
| `SlowPacketTime` | CD + SVS | 50 |
| `SlowPacketSampleSize` | CD + SVS | 300 |
| `MaxLatencyForWeapons` | CD + SVS | 45 |
| `MaxLatencyForPrizes` | CD + SVS | 80 |
| `MaxLatencyForKickOut` | CD + SVS | 120 |
| `LatencyKickOutTime` | CD + SVS | 2200 |
| `CutbackWatermark` | CD + SVS | 2400 |

## [Brick]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `BrickTime` | CD + SVS | 12000 |
| `BrickSpan` | CD + SVS | 7, 20 |

## [Rocket]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `RocketThrust` | CD + SVS | 25 |
| `RocketSpeed` | CD + SVS | 5500 |

## [Door]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `DoorDelay` | CD + SVS | 400, 600 |
| `DoorMode` | CD + SVS | -1 |

## [Misc]  (milestone 1 (BounceFactor) / 3-4)

| Key | Where | Values seen |
|---|---|---|
| `WarpPointDelay` | CD + SVS | 6000 |
| `DecoyAliveTime` | CD + SVS | 3000 |
| `BounceFactor` | CD + SVS | 22 |
| `SendPositionDelay` | CD + SVS | 10 |
| `SlowFrameCheck` | CD + SVS | 0 |
| `AllowSavedShips` | CD + SVS | 1 |
| `SafetyLimit` | CD + SVS | 90000 |
| `FrequencyShift` | CD + SVS | 900 |
| `TickerDelay` | CD + SVS | 1000 |
| `ExtraPositionData` | CD + SVS | 0 |
| `WarpRadiusLimit` | CD + SVS | 1024 |
| `ActivateAppShutdownTime` | CD + SVS | 1500 |
| `NearDeathLevel` | CD + SVS | 0 |
| `VictoryMusic` | CD + SVS | 0, 1 |
| `LevelFiles` | SVS only | graphics.lvz,sound.lvz,misc.lvz,splash.lvz |
| `SlowFrameRate` | SVS only | 0 |
| `MaxTimerDrift` | SVS only | 15 |
| `AntiWarpSettleDelay` | SVS only | 0 |
| `DisableScreenshot` | SVS only | 0 |
| `FrequencyShipTypes` | CD + SVS | 0 |
| `BannerPoints` | CD + SVS | 5000 |
| `MaxLossesToPlay` | CD + SVS | 0 |
| `SpectatorQuiet` | CD + SVS | 0 |
| `TimedGame` | CD + SVS | 0, 180000 |
| `SheepMessage` | CD + SVS | Alpha Zone Map, Map created by MAFIA, Map created by Jolly Roger, Sheep successfully cloned -- hello Dolly, Map named for castle like structure in center of arena. |
| `ResetScoreOnFrequencyChange` | CD + SVS | 0 |
| `MaxPlaying` | CD + SVS | 0 |

## [Spectator]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `HideFlags` | SVS only | 0 |
| `NoXRadar` | SVS only | 0 |

## [Spawn]  (milestone 4)

| Key | Where | Values seen |
|---|---|---|
| `Team0-X` | SVS only | 0 |
| `Team0-Y` | SVS only | 0 |
| `Team0-Radius` | SVS only | 0 |
| `Team1-X` | SVS only | 0 |
| `Team1-Y` | SVS only | 0 |
| `Team1-Radius` | SVS only | 0 |
| `Team2-X` | SVS only | 0 |
| `Team2-Y` | SVS only | 0 |
| `Team2-Radius` | SVS only | 0 |
| `Team3-X` | SVS only | 0 |
| `Team3-Y` | SVS only | 0 |
| `Team3-Radius` | SVS only | 0 |

## [Custom]  (milestone 5 (stats))

| Key | Where | Values seen |
|---|---|---|
| `SaveStatsTime` | CD + SVS | 720000 |

## [Territory]  (milestone 7)

| Key | Where | Values seen |
|---|---|---|
| `RewardDelay` | CD + SVS | 60000 |
| `RewardBaseFlags` | CD + SVS | 8 |
| `RewardMinimumPlayers` | CD + SVS | 5 |
| `RewardPoints` | CD + SVS | 30 |

## [Periodic]  (milestone 7)

| Key | Where | Values seen |
|---|---|---|
| `RewardDelay` | CD + SVS | 0 |
| `RewardMinimumPlayers` | CD + SVS | 16 |
| `RewardPoints` | CD + SVS | 50 |

## [Security]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `SecurityKickOff` | CD + SVS | 1 |
| `S2CKickOutPercentWeapons` | CD + SVS | 700 |
| `SuicideLimit` | CD + SVS | 10 |
| `MaxShipTypeSwitchCount` | CD + SVS | 40 |
| `PacketModificationMax` | CD + SVS | 3 |
| `MaxDeathWithoutFiring` | CD + SVS | 5 |

## [PacketLoss]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `C2SKickOutPercent` | CD + SVS | 750, 800, 820 |
| `C2SNegativeKickOutPercent` | SVS only | 50 |
| `S2CKickOutPercent` | CD + SVS | 750, 800, 820 |
| `SpectatorPercentAdjust` | CD + SVS | 100, 150 |
| `PacketLossDisableWeapons` | CD + SVS | 1 |

## [Routing]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `RadarFavor` | CD + SVS | 3 |
| `CloseEnoughBulletAdjust` | CD + SVS | 256, 512 |
| `CloseEnoughBombAdjust` | CD + SVS | 1800, 2048 |
| `DeathDistance` | CD + SVS | 2048, 2800 |
| `DoubleSendPercent` | CD + SVS | 500, 800, 880 |
| `WallResendCount` | CD + SVS | 1, 2 |

## [King]  (milestone 7 (king of the hill))

| Key | Where | Values seen |
|---|---|---|
| `DeathCount` | CD + SVS | 0 |
| `ExpireTime` | CD + SVS | 30000 |
| `RewardFactor` | CD + SVS | 1000 |
| `NonCrownAdjustTime` | CD + SVS | 3000 |
| `NonCrownMinimumBounty` | CD + SVS | 100 |
| `CrownRecoverKills` | CD + SVS | 3 |

## [Cost]  (milestone 7 (buy zones))

| Key | Where | Values seen |
|---|---|---|
| `Recharge` | CD + SVS | 0, 700 |
| `Energy` | CD + SVS | 0, 100 |
| `Rotation` | CD + SVS | 0, 300 |
| `Stealth` | CD + SVS | 0, 1000 |
| `Cloak` | CD + SVS | 0, 1000 |
| `XRadar` | CD + SVS | 0, 1500 |
| `Gun` | CD + SVS | 0, 500 |
| `Bomb` | CD + SVS | 0, 500 |
| `Bounce` | CD + SVS | 0, 600 |
| `Thrust` | CD + SVS | 0, 250 |
| `Speed` | CD + SVS | 0, 400 |
| `MultiFire` | CD + SVS | 0, 200 |
| `Prox` | CD + SVS | 0, 700 |
| `Super` | CD + SVS | 0 |
| `Shield` | CD + SVS | 0 |
| `Shrap` | CD + SVS | 0, 200 |
| `AntiWarp` | CD + SVS | 0, 400 |
| `Repel` | CD + SVS | 0, 450 |
| `Burst` | CD + SVS | 0 |
| `Decoy` | CD + SVS | 0, 500 |
| `Thor` | CD + SVS | 0, 1000 |
| `Brick` | CD + SVS | 0, 5000 |
| `Rocket` | CD + SVS | 0, 2500 |
| `Portal` | CD + SVS | 0, 1800 |
| `PurchaseAnytime` | CD + SVS | 0 |

## [Owner]  (milestone 3)

| Key | Where | Values seen |
|---|---|---|
| `UserId` | CD + SVS | -1 |
| `Name` | CD + SVS | None |
