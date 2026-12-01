// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{Anchor::*, Extent::*, Placement, SpriteSpec};
use HudPart::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HudPart {
    ScannerFrame,
    Crosshair,
    CrosshairHitMark,
    ScannerRed,
    ScannerBlue,
    ScannerHPointer,
    ZXScannerArrow,
    ZWScannerArrow,
    LeftScannerDisplayRed,
    LeftScannerDisplayBlue,
    RightScannerDisplayRed,
    RightScannerDisplayBlue,
    HeathBarRed,
    HeathBarBlue,
    EnergyGunBarRed,
    EnergyGunBarBlue,
    EnergyGunImage,
    ObstacleGunBarRed,
    ObstacleGunBarBlue,
    ObstacleGunImage,
    MachinegunBarRed,
    MachinegunBarBlue,
    MachinegunImage,
    ShotgunBarRed,
    ShotgunBarBlue,
    ShotgunImage,
    ScoreBar,
    RedFlagMark,
    BlueFlagMark,
    FirstScoreMarkRed,
    SecondScoreMarkRed,
    ThirdScoreMarkRed,
    FinalScoreMarkRed,
    FirstScoreMarkBlue,
    SecondScoreMarkBlue,
    ThirdScoreMarkBlue,
    FinalScoreMarkBlue,
    RedTeamBacklight,
    BlueTeamBacklight,
    RedTeamWinTitle,
    BlueTeamWinTitle,
    JoinRedTeamTitle,
    JoinBlueTeamTitle,
    RedFlagBacklight,
    BlueFlagBacklight,
    WAimFrame,
    TitlePressTForTutorial,
    TitlePressPToPlayOnline,
    TitleConnectingToServer,
    TitleConnectedToServer,
    TitleConnectedToServerAndWaitingForOthers,
    TitleConnectionFailedServerNotFound,
    TitleConnectionFailedServerIsFull,
    TitleConnectionFailedServerError,
    TitleConnectionFailedLostConnection,
    TitleConnectionFailedOldVersion,
    RotatorTutorialDraft,
    RotatorDraft,
    XwzMinimap,
}

pub const PLAYER: &[SpriteSpec] = &[
    SpriteSpec::new(
        ScannerFrame,
        None,
        Placement::new(CenterDown, [0.0, -1.0], Width(0.322)),
        1317.0 / 393.0,
    )
    .visible(),
    SpriteSpec::new(
        Crosshair,
        Some(crate::embedded_asset!("textures/crosshair_hud.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Height(0.04)),
        61.0 / 61.0,
    ),
    SpriteSpec::new(
        CrosshairHitMark,
        Some(crate::embedded_asset!("textures/crosshair_hit_mark.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Height(0.055)),
        115.0 / 115.0,
    ),
    SpriteSpec::new(
        ScannerRed,
        Some(crate::embedded_asset!("textures/orange_scanner_hud.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Both(1.0, 1.0)),
        1317.0 / 393.0,
    )
    .child_of(ScannerFrame)
    .masked(
        crate::embedded_asset!("textures/scanner_progress_bar_mask.png"),
        [0.993, 0.07, 2.0],
    ),
    SpriteSpec::new(
        ScannerBlue,
        Some(crate::embedded_asset!("textures/blue_scanner_hud.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Both(1.0, 1.0)),
        1317.0 / 393.0,
    )
    .child_of(ScannerFrame)
    .masked(
        crate::embedded_asset!("textures/scanner_progress_bar_mask.png"),
        [0.993, 0.07, 2.0],
    ),
    SpriteSpec::new(
        ScannerHPointer,
        Some(crate::embedded_asset!("textures/scanner_pointer_hud.png")),
        Placement::new(CenterCenter, [0.0, -0.3], Both(0.0315, 0.053)),
        20.0 / 8.0,
    )
    .child_of(ScannerFrame)
    .layer(1),
    SpriteSpec::new(
        ZXScannerArrow,
        Some(crate::embedded_asset!("textures/scanner_arrow_hud.png")),
        Placement::new(CenterCenter, [-0.305, 0.063], Both(0.229, 0.81)),
        144.0 / 144.0,
    )
    .child_of(ScannerFrame)
    .layer(1),
    SpriteSpec::new(
        ZWScannerArrow,
        Some(crate::embedded_asset!("textures/scanner_arrow_hud.png")),
        Placement::new(CenterCenter, [0.305, 0.063], Both(0.229, 0.81)),
        144.0 / 144.0,
    )
    .child_of(ScannerFrame)
    .layer(1),
    SpriteSpec::new(
        LeftScannerDisplayRed,
        None,
        Placement::new(CenterCenter, [-0.305, 0.063], Both(0.229, 0.81)),
        1.0 / 1.0,
    )
    .child_of(ScannerFrame)
    .layer(2),
    SpriteSpec::new(
        LeftScannerDisplayBlue,
        None,
        Placement::new(CenterCenter, [-0.305, 0.063], Both(0.229, 0.81)),
        1.0 / 1.0,
    )
    .child_of(ScannerFrame)
    .layer(2),
    SpriteSpec::new(
        RightScannerDisplayRed,
        None,
        Placement::new(CenterCenter, [0.305, 0.063], Both(0.229, 0.81)),
        1.0 / 1.0,
    )
    .child_of(ScannerFrame)
    .layer(2),
    SpriteSpec::new(
        RightScannerDisplayBlue,
        None,
        Placement::new(CenterCenter, [0.305, 0.063], Both(0.229, 0.81)),
        1.0 / 1.0,
    )
    .child_of(ScannerFrame)
    .layer(2),
    SpriteSpec::new(
        HeathBarRed,
        Some(crate::embedded_asset!(
            "textures/health_bar_texture_hud.png"
        )),
        Placement::new(DownLeft, [-1.0, -1.0], Width(0.224)),
        915.0 / 192.0,
    )
    .masked(
        crate::embedded_asset!("textures/orange_health_bar_mask_hud.png"),
        [0.17, 0.95, 0.0],
    ),
    SpriteSpec::new(
        HeathBarBlue,
        Some(crate::embedded_asset!(
            "textures/health_bar_texture_hud.png"
        )),
        Placement::new(DownLeft, [-1.0, -1.0], Width(0.224)),
        915.0 / 192.0,
    )
    .masked(
        crate::embedded_asset!("textures/blue_health_bar_mask_hud.png"),
        [0.17, 0.95, 0.0],
    ),
    SpriteSpec::new(
        EnergyGunBarRed,
        Some(crate::embedded_asset!(
            "textures/energy_gun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 192.0,
    )
    .masked(
        crate::embedded_asset!("textures/orange_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        EnergyGunBarBlue,
        Some(crate::embedded_asset!(
            "textures/energy_gun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 192.0,
    )
    .masked(
        crate::embedded_asset!("textures/blue_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        EnergyGunImage,
        Some(crate::embedded_asset!("textures/energy_gun_image.png")),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        456.0 / 199.0,
    ),
    SpriteSpec::new(
        ObstacleGunBarRed,
        Some(crate::embedded_asset!(
            "textures/obstacle_gun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 193.0,
    )
    .masked(
        crate::embedded_asset!("textures/orange_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        ObstacleGunBarBlue,
        Some(crate::embedded_asset!(
            "textures/obstacle_gun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 193.0,
    )
    .masked(
        crate::embedded_asset!("textures/blue_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        ObstacleGunImage,
        Some(crate::embedded_asset!("textures/obstacle_gun_image.png")),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 397.0,
    ),
    SpriteSpec::new(
        MachinegunBarRed,
        Some(crate::embedded_asset!(
            "textures/machinegun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 192.0,
    )
    .masked(
        crate::embedded_asset!("textures/orange_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        MachinegunBarBlue,
        Some(crate::embedded_asset!(
            "textures/machinegun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 192.0,
    )
    .masked(
        crate::embedded_asset!("textures/blue_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        MachinegunImage,
        Some(crate::embedded_asset!("textures/machinegun_image.png")),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        456.0 / 199.0,
    ),
    SpriteSpec::new(
        ShotgunBarRed,
        Some(crate::embedded_asset!(
            "textures/shotgun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 191.0,
    )
    .masked(
        crate::embedded_asset!("textures/orange_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        ShotgunBarBlue,
        Some(crate::embedded_asset!(
            "textures/shotgun_bar_texture_hud.png"
        )),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        915.0 / 191.0,
    )
    .masked(
        crate::embedded_asset!("textures/blue_gun_bar_mask_hud.png"),
        [0.95, 0.17, 1.0],
    ),
    SpriteSpec::new(
        ShotgunImage,
        Some(crate::embedded_asset!("textures/shotgun_image.png")),
        Placement::new(DownRight, [1.0, -1.0], Width(0.224)),
        456.0 / 167.0,
    ),
    SpriteSpec::new(
        ScoreBar,
        Some(crate::embedded_asset!("textures/score_bar.png")),
        Placement::new(CenterTop, [0.0, 1.0], Width(0.345)),
        753.0 / 69.0,
    ),
    SpriteSpec::new(
        RedFlagMark,
        Some(crate::embedded_asset!("textures/orange_flag_mark.png")),
        Placement::new(TopLeft, [0.00, 1.0], Width(0.03)),
        63.0 / 68.0,
    ),
    SpriteSpec::new(
        BlueFlagMark,
        Some(crate::embedded_asset!("textures/blue_flag_mark.png")),
        Placement::new(TopRight, [0.00, 1.0], Width(0.03)),
        63.0 / 68.0,
    ),
    SpriteSpec::new(
        FirstScoreMarkRed,
        Some(crate::embedded_asset!("textures/orange_score_mark.png")),
        Placement::new(TopLeft, [0.1167, 1.0], Width(0.00633)),
        14.0 / 69.0,
    ),
    SpriteSpec::new(
        SecondScoreMarkRed,
        Some(crate::embedded_asset!("textures/orange_score_mark.png")),
        Placement::new(TopLeft, [0.1691, 1.0], Width(0.00633)),
        14.0 / 69.0,
    ),
    SpriteSpec::new(
        ThirdScoreMarkRed,
        Some(crate::embedded_asset!("textures/orange_score_mark.png")),
        Placement::new(TopLeft, [0.222, 1.0], Width(0.00633)),
        14.0 / 69.0,
    ),
    SpriteSpec::new(
        FinalScoreMarkRed,
        Some(crate::embedded_asset!(
            "textures/orange_last_score_mark.png"
        )),
        Placement::new(TopLeft, [0.278, 1.0], Width(0.0267)),
        58.0 / 69.0,
    ),
    SpriteSpec::new(
        FirstScoreMarkBlue,
        Some(crate::embedded_asset!("textures/blue_score_mark.png")),
        Placement::new(TopRight, [-0.1167, 1.0], Width(0.00633)),
        14.0 / 69.0,
    ),
    SpriteSpec::new(
        SecondScoreMarkBlue,
        Some(crate::embedded_asset!("textures/blue_score_mark.png")),
        Placement::new(TopRight, [-0.1691, 1.0], Width(0.00633)),
        14.0 / 69.0,
    ),
    SpriteSpec::new(
        ThirdScoreMarkBlue,
        Some(crate::embedded_asset!("textures/blue_score_mark.png")),
        Placement::new(TopRight, [-0.2218, 1.0], Width(0.00633)),
        14.0 / 69.0,
    ),
    SpriteSpec::new(
        FinalScoreMarkBlue,
        Some(crate::embedded_asset!("textures/blue_last_score_mark.png")),
        Placement::new(TopRight, [-0.278, 1.0], Width(0.0267)),
        57.0 / 68.0,
    ),
    SpriteSpec::new(
        WAimFrame,
        Some(crate::embedded_asset!("textures/w_aim_frame.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Width(0.33)),
        653.0 / 338.0,
    ),
    SpriteSpec::new(
        TitlePressTForTutorial,
        Some(crate::embedded_asset!("textures/press_t_for_tutorial.png")),
        Placement::new(TopLeft, [-1.0, 1.0], Width(0.23)),
        1104.0 / 76.0,
    ),
];

pub const SESSION: &[SpriteSpec] = &[
    SpriteSpec::new(
        RedTeamBacklight,
        Some(crate::embedded_asset!("textures/orange_team_backlight.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Both(1.0, 1.0)),
        480.0 / 253.0,
    ),
    SpriteSpec::new(
        BlueTeamBacklight,
        Some(crate::embedded_asset!("textures/blue_team_backlight.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Both(1.0, 1.0)),
        480.0 / 253.0,
    ),
    SpriteSpec::new(
        RedTeamWinTitle,
        Some(crate::embedded_asset!("textures/orange_team_win.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Width(0.3)),
        513.0 / 135.0,
    ),
    SpriteSpec::new(
        BlueTeamWinTitle,
        Some(crate::embedded_asset!("textures/blue_team_win.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Width(0.3)),
        513.0 / 135.0,
    ),
    SpriteSpec::new(
        JoinRedTeamTitle,
        Some(crate::embedded_asset!("textures/join_orange_team.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Width(0.45)),
        758.0 / 141.0,
    ),
    SpriteSpec::new(
        JoinBlueTeamTitle,
        Some(crate::embedded_asset!("textures/join_blue_team.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Width(0.45)),
        758.0 / 141.0,
    ),
    SpriteSpec::new(
        TitlePressPToPlayOnline,
        Some(crate::embedded_asset!(
            "textures/press_p_to_play_online.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        1114.0 / 138.0,
    ),
    SpriteSpec::new(
        TitleConnectingToServer,
        Some(crate::embedded_asset!("textures/connecting_to_server.png")),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        557.0 / 38.0,
    ),
    SpriteSpec::new(
        TitleConnectedToServer,
        Some(crate::embedded_asset!("textures/connected_to_server.png")),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        557.0 / 38.0,
    ),
    SpriteSpec::new(
        TitleConnectedToServerAndWaitingForOthers,
        Some(crate::embedded_asset!(
            "textures/connected_to_server_and_wait_for_others.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        1114.0 / 259.0,
    ),
    SpriteSpec::new(
        TitleConnectionFailedServerNotFound,
        Some(crate::embedded_asset!(
            "textures/connection_failed_server_not_found.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        557.0 / 38.0,
    ),
    SpriteSpec::new(
        TitleConnectionFailedServerIsFull,
        Some(crate::embedded_asset!(
            "textures/connection_failed_server_is_full.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        549.0 / 36.0,
    ),
    SpriteSpec::new(
        TitleConnectionFailedServerError,
        Some(crate::embedded_asset!(
            "textures/connection_failed_server_error.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        549.0 / 36.0,
    ),
    SpriteSpec::new(
        TitleConnectionFailedLostConnection,
        Some(crate::embedded_asset!(
            "textures/connection_failed_lost_connection.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        549.0 / 36.0,
    ),
    SpriteSpec::new(
        TitleConnectionFailedOldVersion,
        Some(crate::embedded_asset!(
            "textures/connection_failed_old_version.png"
        )),
        Placement::new(TopRight, [1.0, 1.0], Width(0.23)),
        1114.0 / 76.0,
    ),
];

pub const EXAMPLE: &[SpriteSpec] = &[
    SpriteSpec::new(
        RedFlagBacklight,
        Some(crate::embedded_asset!("textures/orange_team_backlight.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Both(1.0, 1.0)),
        480.0 / 253.0,
    ),
    SpriteSpec::new(
        BlueFlagBacklight,
        Some(crate::embedded_asset!("textures/blue_team_backlight.png")),
        Placement::new(CenterCenter, [0.0, 0.0], Both(1.0, 1.0)),
        480.0 / 253.0,
    ),
];

pub const OBSTACLE: &[SpriteSpec] = &[
    SpriteSpec::new(
        RotatorTutorialDraft,
        Some(crate::embedded_asset!(
            "textures/rotator_tutorial_draft.png"
        )),
        Placement::new(CenterCenter, [0.0, 0.0], Height(1.0)),
        4096.0 / 2160.0,
    )
    .layer(3),
    SpriteSpec::new(
        RotatorDraft,
        Some(crate::embedded_asset!("textures/rotator_draft.png")),
        Placement::new(DownRight, [1.0, -1.0], Width(0.35)),
        760.0 / 558.0,
    )
    .layer(1),
    SpriteSpec::new(
        XwzMinimap,
        None,
        Placement::new(CenterCenter, [0.55, -0.55], Both(0.35, 0.35)),
        1.0 / 1.0,
    )
    .visible(),
];
