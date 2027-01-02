//! Cuaca, konfigurasi, tabrakan, kendaraan, dan antarmuka WASM.

#[cfg(test)]
mod weather_tests {
    use crate::game::config::GameConfig;
    use crate::game::weather::*;

    #[test]
    fn wind_levels_follow_the_thermometer_thresholds() {
        let c = GameConfig::default();
        let cases = [(0.0, 0.0), (59.9, 0.0), (60.0, 12.0), (70.0, 24.0), (74.9, 24.0), (75.0, 32.0),
            (80.0, 40.0), (85.0, 48.0), (90.0, 60.0), (95.0, 72.0), (100.0, 72.0)];
        for (percent, push) in cases {
            assert_eq!(wind_vector(&c, percent).x, push, "{percent}%");
            assert_eq!(wind_vector(&c, percent).y, 0.0);
        }
    }

    #[test]
    fn wind_stages_group_the_seven_levels_as_2_3_2() {
        let c = GameConfig::default();
        let stages: Vec<u8> = [59.0, 60.0, 70.0, 75.0, 80.0, 85.0, 90.0, 95.0]
            .iter()
            .map(|&p| wind_stage(wind_level(&c, p)))
            .collect();
        assert_eq!(stages, vec![0, 1, 1, 2, 2, 2, 3, 3]);
    }

    #[test]
    fn weather_phase_changes_at_the_first_threshold_and_at_100() {
        let c = GameConfig::default();
        assert_eq!(phase(&c, 10.0), WeatherPhase::Clear);
        assert_eq!(phase(&c, 60.0), WeatherPhase::Cloudy);
        assert_eq!(phase(&c, 100.0), WeatherPhase::Rain);
    }

    #[test]
    fn clock_is_capped_and_reports_remaining_time() {
        let mut clock = RainClock::new(150.0);
        clock.advance(75.0);
        assert_eq!((clock.percent(), clock.remaining()), (50.0, 75.0));
        clock.advance(999.0);
        assert!(clock.expired());
        assert_eq!(clock.percent(), 100.0);
        clock.reset();
        assert_eq!(clock.elapsed(), 0.0);
    }

    #[test]
    fn no_wind_push_exceeds_walking_speed_so_gato_can_always_walk_home() {
        let c = GameConfig::default();
        assert!(c.wind_push.iter().all(|&p| p < c.walk_speed));
        assert!(c.wind_push.windows(2).all(|w| w[0] <= w[1]));
    }
}

#[cfg(test)]
mod config_tests {
    use crate::game::bridge::MathError;
    use crate::game::config::GameConfig;

    #[test]
    fn invalid_configuration_is_rejected() {
        let mut c = GameConfig::default();
        c.wind_thresholds[2] = 10.0; // tidak menaik
        assert_eq!(c.validate().unwrap_err(), MathError::InvalidValue);
        let mut c = GameConfig::default();
        c.rain_duration = 0.0;
        assert_eq!(c.validate().unwrap_err(), MathError::InvalidValue);
        let mut c = GameConfig::default();
        c.walk_speed = f32::NAN;
        assert_eq!(c.validate().unwrap_err(), MathError::NonFiniteValue);
        let mut c = GameConfig::default();
        c.run_speed = 50.0; // lebih lambat dari jalan
        assert_eq!(c.validate().unwrap_err(), MathError::InvalidValue);
    }
}

#[cfg(test)]
mod collision_tests {
    use crate::game::bridge::Vector2;
    use crate::game::collision::*;
    use crate::game::map::Rect;

    #[test]
    fn slides_along_a_wall_instead_of_stopping() {
        let wall = [Rect::new(100.0, 0.0, 20.0, 1000.0)];
        let bounds = Rect::new(0.0, 0.0, 2000.0, 1000.0);
        // Menuju kanan dan ke bawah; dinding menghentikan X tetapi Y tetap berjalan.
        let p = move_and_slide(Vector2::new(80.0, 100.0), Vector2::new(10.0, 10.0), 32.0, &wall, &bounds);
        assert_eq!(p, Vector2::new(80.0, 110.0));
    }

    #[test]
    fn stays_inside_the_map() {
        let bounds = Rect::new(0.0, 0.0, 200.0, 200.0);
        let p = move_and_slide(Vector2::new(20.0, 20.0), Vector2::new(-50.0, -50.0), 32.0, &[], &bounds);
        assert_eq!(p, Vector2::new(16.0, 16.0));
    }

    #[test]
    fn segment_rect_intersection_cases() {
        let r = Rect::new(10.0, 10.0, 10.0, 10.0);
        assert!(segment_intersects(Vector2::new(0.0, 15.0), Vector2::new(30.0, 15.0), &r));
        assert!(!segment_intersects(Vector2::new(0.0, 0.0), Vector2::new(30.0, 0.0), &r));
        assert!(!segment_intersects(Vector2::new(0.0, 15.0), Vector2::new(5.0, 15.0), &r), "berhenti sebelum kotak");
        assert!(segment_intersects(Vector2::new(15.0, 15.0), Vector2::new(16.0, 16.0), &r), "dimulai di dalam");
        assert!(segment_intersects(Vector2::new(0.0, 0.0), Vector2::new(30.0, 30.0), &r), "diagonal");
    }

    #[test]
    fn rect_distance_and_jumpable_rule() {
        let r = Rect::new(0.0, 0.0, 32.0, 32.0);
        assert_eq!(r.distance_to(Vector2::new(16.0, 16.0)), 0.0);
        assert_eq!(r.distance_to(Vector2::new(35.0, 16.0)), 3.0);
        assert_eq!(r.distance_to(Vector2::new(35.0, 36.0)), 5.0);
        assert!(r.jumpable());
        assert!(Rect::new(0.0, 0.0, 32.0, 1080.0).jumpable(), "aliran sempit setinggi peta");
        assert!(!Rect::new(0.0, 0.0, 96.0, 1080.0).jumpable());
    }
}

#[cfg(test)]
mod vehicle_tests {
    use crate::game::bridge::Vector2;
    use crate::game::map::{VehicleKind, VehicleLane};
    use crate::game::vehicle::Vehicle;

    #[test]
    fn vehicle_drives_in_a_line_and_wraps_without_reversing() {
        let lane = VehicleLane {
            kind: VehicleKind::Motor,
            start: Vector2::new(0.0, 0.0),
            end: Vector2::new(0.0, 256.0),
            speed: 256.0,
        };
        let mut v = Vehicle::new(lane);
        v.update(0.5).unwrap();
        assert_eq!(v.position, Vector2::new(0.0, 128.0));
        v.update(0.6).unwrap(); // melewati ujung jalan
        assert_eq!(v.position, Vector2::new(0.0, 0.0));
        assert_eq!((v.rect().w, v.rect().h), (32.0, 64.0), "kotak tegak untuk jalur vertikal");
    }
}

#[cfg(test)]
mod wasm_api_tests {
    use crate::wasm_api::GameHandle;

    #[test]
    fn handle_runs_a_full_command_update_snapshot_save_cycle_with_json() {
        let mut h = GameHandle::new().ok().unwrap();
        let events = h.command("start").ok().unwrap();
        assert!(events.contains("Started"));
        let events = h
            .update("{\"dx\":-1,\"run\":true}", 0.5)
            .ok()
            .unwrap();
        assert_eq!(events, "[]");
        let snap: serde_json::Value = serde_json::from_str(&h.snapshot().ok().unwrap()).unwrap();
        assert_eq!(snap["status"], "Playing");
        assert!(snap["player"]["x"].as_f64().unwrap() < 15240.0);
        let save = h.save_json().ok().unwrap();
        assert!(save.contains("\"checkpoint\":0"));
        h.load_json("{\"checkpoint\":1,\"elapsed_seconds\":42.0,\"attempts\":2}").ok().unwrap();
        let snap: serde_json::Value = serde_json::from_str(&h.snapshot().ok().unwrap()).unwrap();
        assert_eq!(snap["checkpoint"], 1);
        let report: serde_json::Value = serde_json::from_str(&h.analysis_json().ok().unwrap()).unwrap();
        assert_eq!(report.as_array().unwrap().len(), 13);
    }
}
