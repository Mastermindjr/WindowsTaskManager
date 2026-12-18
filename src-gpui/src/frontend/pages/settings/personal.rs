//! Personal startup preferences are independent of Windows authorization.
use super::*;
use crate::frontend::widgets::{ButtonExt, ToastKind};
use argus_core::profile::{self, Profile};

fn title(profile: Profile) -> &'static str {
    match profile {
        Profile::Basic => "settings.personalBasic",
        Profile::Monitoring => "settings.personalMonitoring",
        Profile::Administration => "settings.personalAdministration",
    }
}
enum Change {
    Save(Profile),
    Token,
    Driver(std::path::PathBuf, bool),
}

impl Desktop {
    pub(super) fn personal_cards(&self, cards: &mut Vec<SectionCard>, cx: &mut Context<Self>) {
        let saved = crate::admin::default_profile();
        let busy = self.overlay.busy.contains("personal");
        let choices = self.select(
            "personal-default",
            label("settings.personalDefault"),
            Profile::ALL.iter().map(|p| label(title(*p))).collect(),
            Profile::ALL.iter().position(|p| *p == saved),
            busy || self.options.fixture.is_some(),
            |this, index, _, cx| {
                if let Some(value) = Profile::ALL.get(index) {
                    this.personal_change(Change::Save(*value), cx);
                }
            },
            cx,
        );
        let elevated = self.held.info.elevated;
        let token = if elevated {
            "settings.administrator.currentAdmin"
        } else {
            "settings.administrator.currentStandard"
        };
        let action = if elevated {
            "settings.personalBack"
        } else {
            "settings.personalOnce"
        };
        let mut controls = vec![];
        if argus_service::admin::supported() {
            let switch = self
                .btn("personal-session", label(action), None, Tone::Plain)
                .inert(
                    busy || self.options.test
                        || (!elevated
                            && !self.held.administrator.get().is_some_and(|s| s.eligible)),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask(
                        label(action),
                        label("settings.personalSession"),
                        label(action),
                        false,
                        |this, _, cx| this.personal_change(Change::Token, cx),
                        window,
                        cx,
                    )
                }));
            controls.push(switch.into_any_element());
        }
        cards.push(self.setting_text(
            "personal-profile",
            "ShieldIcon",
            title(profile::current()),
            token,
            controls,
        ));
        cards.push(self.setting_text(
            "personal-start",
            "PowerIcon",
            "settings.personalDefault",
            "settings.personalNext",
            vec![choices],
        ));
    }

    pub(super) fn pawnio_card(&self, cx: &mut Context<Self>) -> SectionCard {
        let disabled = self.options.test
            || self.held.settings.kernel_sensors
            || !self.held.info.elevated
            || self.overlay.busy.contains("personal")
            || self.overlay.busy.contains("sensors");
        let controls = [
            (
                "personal-install-driver",
                "settings.privilege.install.action",
                false,
            ),
            (
                "personal-remove-driver",
                "settings.privilege.uninstall.action",
                true,
            ),
        ]
        .into_iter()
        .map(|(id, key, remove)| {
            self.btn(id, label(key), None, Tone::Plain)
                .inert(disabled)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask(
                        format!("PawnIO 2.2.0 · {}", label(key)),
                        label("settings.personalPawn"),
                        label(key),
                        remove,
                        move |this, window, cx| {
                            let dialog = rfd::FileDialog::new()
                                .set_title("PawnIO 2.2.0")
                                .add_filter("PawnIO", &["exe"]);
                            let Some(picker) =
                                this.start_picker(window, cx, "pawnio", dialog, false)
                            else {
                                return;
                            };
                            cx.spawn(async move |this, cx| {
                                if let Some(path) = picker.choose().await {
                                    let _ = this.update(cx, |this, cx| {
                                        this.personal_change(Change::Driver(path, remove), cx)
                                    });
                                }
                            })
                            .detach();
                        },
                        window,
                        cx,
                    )
                }))
                .into_any_element()
        })
        .collect();
        self.setting_text(
            "personal-pawn",
            "ShieldIcon",
            "settings.personalDriver",
            "settings.personalPawn",
            controls,
        )
    }

    fn personal_change(&mut self, change: Change, cx: &mut Context<Self>) {
        if self.options.fixture.is_some()
            || self.overlay.busy.contains("personal")
            || (self.options.test && !matches!(change, Change::Save(_)))
        {
            return;
        }
        if matches!(change, Change::Driver(..))
            && (self.held.settings.kernel_sensors || self.overlay.busy.contains("sensors"))
        {
            return;
        }
        self.overlay.busy.insert("personal".into());
        let host = self.host.clone();
        let work = cx.background_executor().spawn(async move {
            match change {
                Change::Save(value) => crate::admin::save_default(&host, value),
                Change::Token => crate::admin::change_token(&host),
                Change::Driver(path, remove) => argus_service::driver::manage_local(&path, remove)
                    .map_err(|e| crate::errors::format_driver_error(&e)),
            }
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                this.overlay.busy.remove("personal");
                match result {
                    Ok(()) => this.notify_toast(ToastKind::Success, label("settings.personalDone")),
                    Err(error) => this.notify_toast(ToastKind::Error, error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
