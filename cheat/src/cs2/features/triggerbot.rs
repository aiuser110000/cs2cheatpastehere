use std::time::{Duration, Instant};

use rand::Rng;

use crate::{
    config::Config,
    cs2::{CS2, Player},
    os::mouse::Mouse,
    utils,
};

/// RageNova-style external triggerbot.
/// Fires a short click when crosshair is on an enemy, with cooldown between shots.
impl CS2 {
    fn trigger_dbg(&mut self, msg: &str) {
        let now = Instant::now();
        let should = self
            .trigger
            .last_debug
            .map(|t| now.duration_since(t) > Duration::from_millis(400))
            .unwrap_or(true);
        if should {
            utils::info!("[trigger] {msg}");
            self.trigger.last_debug = Some(now);
        }
    }

    pub fn triggerbot(&mut self, config: &Config, mouse: &mut Mouse) {
        self.triggerbot_shoot(mouse);

        let hotkey = config.aim.triggerbot_hotkey;
        let settings = self.triggerbot_config(config).clone();
        let mode = settings.mode;

        if !settings.enabled {
            self.trigger.active = false;
            self.cancel_triggerbot(mouse);
            return;
        }

        if !Self::check_hotkey(&self.input, mode, hotkey, &mut self.trigger.active) {
            self.cancel_triggerbot(mouse);
            return;
        }

        // already holding / in cooldown
        if self.trigger.mouse_down {
            return;
        }
        if self
            .trigger
            .next_shot
            .map(|t| Instant::now() < t)
            .unwrap_or(false)
        {
            return;
        }

        let Some(local) = Player::local_player(self) else {
            return;
        };

        // flash / scope gates
        if settings.flash_check && local.is_flashed(self) {
            return;
        }
        if settings.scope_check && local.is_scoped(self) == Some(false) {
            // snipers etc — optional
        }

        // crosshair target via m_iIDEntIndex
        let target = local.crosshair_entity(self);
        let Some(target) = target else {
            self.trigger_dbg("no enemy on crosshair");
            return;
        };

        if target.team(self) == local.team(self) {
            return;
        }
        if !target.is_alive(self) {
            return;
        }

        if settings.head_only && !target.is_on_head(self) {
            self.trigger_dbg("not on head");
            return;
        }

        if settings.velocity_check {
            let vel = local.velocity(self).length();
            if vel > 30.0 {
                return;
            }
        }

        // fire
        let mut rng = rand::thread_rng();
        let delay_ms = rng.gen_range(settings.delay.clone());
        let hold = Duration::from_millis(settings.shot_duration.max(20));
        let delay = Duration::from_millis(delay_ms);

        mouse.left_down();
        self.trigger.mouse_down = true;
        self.trigger.shot_end = Some(Instant::now() + hold);
        self.trigger.next_shot = Some(Instant::now() + hold + delay);

        utils::info!(
            "[trigger] FIRE hold={}ms cooldown={}ms",
            hold.as_millis(),
            delay_ms
        );
    }

    pub fn triggerbot_shoot(&mut self, mouse: &mut Mouse) {
        let now = Instant::now();
        if self.trigger.shot_end.is_some_and(|end| now >= end) {
            if self.trigger.mouse_down {
                mouse.left_up();
            }
            self.trigger.mouse_down = false;
            self.trigger.shot_end = None;
        }
    }

    fn cancel_triggerbot(&mut self, mouse: &mut Mouse) {
        if self.trigger.mouse_down {
            mouse.left_up();
            self.trigger.mouse_down = false;
            self.trigger.shot_end = None;
        }
    }
}
