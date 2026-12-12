#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use peacevault_core::{Command, CoreEngine, EventQueue, Rule, RuleAction, RuleTargetKind};
#[cfg(windows)]
use peacevault_core::{MonitorEvent, MonitorEventKind, MonitorSource, ObservedTarget};
#[cfg(windows)]
use std::path::PathBuf;
#[cfg(windows)]
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(windows)]
use zeroize::Zeroize;

#[cfg(windows)]
use peacevault_monitor::{PollingConfig, ProcessMonitorMessage, ProcessMonitorService};
#[cfg(windows)]
use peacevault_windows::{SecuritySession, UnlockResult};
#[cfg(windows)]
use std::{sync::mpsc::Receiver, time::Duration};

#[cfg(windows)]
fn default_config_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .map(|root| {
            let vault = root.join("PeaceVault").join("config.enc");
            let legacy = root.join("PeaceLocker").join("config.enc");
            if vault.exists() || !legacy.exists() {
                vault
            } else {
                legacy
            }
        })
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PeaceVault")
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([800.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PeaceVault",
        options,
        Box::new(|_cc| Ok(Box::new(PeaceVaultApp::default()))),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppSection {
    Overview,
    Protection,
    Monitoring,
    Rules,
    Activity,
    Security,
    Notifications,
    Settings,
}

impl AppSection {
    const ALL: [(Self, &'static str); 8] = [
        (Self::Overview, "[01] OVERVIEW"),
        (Self::Protection, "[02] PROTECTION"),
        (Self::Monitoring, "[03] MONITORING"),
        (Self::Rules, "[04] RULES"),
        (Self::Activity, "[05] ACTIVITY"),
        (Self::Security, "[06] SECURITY"),
        (Self::Notifications, "[07] NOTIFICATIONS"),
        (Self::Settings, "[08] SETTINGS"),
    ];
}

struct PeaceVaultApp {
    active_section: AppSection,
    #[cfg(windows)]
    security_message: String,
    #[cfg(windows)]
    security_path: Option<PathBuf>,
    #[cfg(windows)]
    security_configured: bool,
    #[cfg(windows)]
    security_session: Option<SecuritySession>,
    #[cfg(windows)]
    pin_input: String,
    #[cfg(windows)]
    pin_confirmation: String,
    #[cfg(windows)]
    recovery_codes: Vec<String>,
    core: CoreEngine,
    event_queue: EventQueue,
    #[cfg(windows)]
    next_event_id: u128,
    matched_rule_count: usize,
    last_event: String,
    monitor_error: Option<String>,
    #[cfg(windows)]
    process_monitor: Option<ProcessMonitorService>,
    #[cfg(windows)]
    process_receiver: Option<Receiver<ProcessMonitorMessage>>,
    #[cfg(windows)]
    process_monitor_status: String,
    #[cfg(windows)]
    inaccessible_count: u32,
    #[cfg(windows)]
    explorer_monitor: Option<peacevault_windows::ExplorerMonitorService>,
    #[cfg(windows)]
    explorer_receiver: Option<Receiver<peacevault_windows::ExplorerMonitorMessage>>,
    #[cfg(windows)]
    explorer_tracker: peacevault_monitor::ExplorerTracker,
    #[cfg(windows)]
    explorer_status: String,
    #[cfg(windows)]
    explorer_window_count: usize,
    #[cfg(windows)]
    browser_monitor: Option<peacevault_windows::BrowserMonitorService>,
    #[cfg(windows)]
    browser_receiver: Option<Receiver<peacevault_windows::BrowserMonitorMessage>>,
    #[cfg(windows)]
    browser_tracker: peacevault_monitor::BrowserTracker,
    #[cfg(windows)]
    browser_status: String,
    #[cfg(windows)]
    browser_last_host: String,
    rule_label: String,
    rule_target: String,
    rule_kind: RuleTargetKind,
    rule_action: peacevault_core::RuleAction,
    editing_rule_id: Option<u64>,
    rule_error: Option<String>,
}
impl Default for PeaceVaultApp {
    fn default() -> Self {
        #[cfg(windows)]
        let security_path = default_config_path();
        #[cfg(windows)]
        let security_configured = security_path
            .as_ref()
            .is_some_and(|path| SecuritySession::configuration_exists(path.clone()));
        #[allow(unused_mut)]
        let mut app = Self {
            active_section: AppSection::Overview,
            #[cfg(windows)]
            security_message: "Security session is locked".into(),
            #[cfg(windows)]
            security_path,
            #[cfg(windows)]
            security_configured,
            #[cfg(windows)]
            security_session: None,
            #[cfg(windows)]
            pin_input: String::new(),
            #[cfg(windows)]
            pin_confirmation: String::new(),
            #[cfg(windows)]
            recovery_codes: Vec::new(),
            core: CoreEngine::new(),
            event_queue: EventQueue::new(1024),
            #[cfg(windows)]
            next_event_id: 1,
            matched_rule_count: 0,
            last_event: "No process events observed".into(),
            monitor_error: None,
            #[cfg(windows)]
            process_monitor: None,
            #[cfg(windows)]
            process_receiver: None,
            #[cfg(windows)]
            process_monitor_status: "Not started".into(),
            #[cfg(windows)]
            inaccessible_count: 0,
            #[cfg(windows)]
            explorer_monitor: None,
            #[cfg(windows)]
            explorer_receiver: None,
            #[cfg(windows)]
            explorer_tracker: peacevault_monitor::ExplorerTracker::default(),
            #[cfg(windows)]
            explorer_status: "Not started".into(),
            #[cfg(windows)]
            explorer_window_count: 0,
            #[cfg(windows)]
            browser_monitor: None,
            #[cfg(windows)]
            browser_receiver: None,
            #[cfg(windows)]
            browser_tracker: peacevault_monitor::BrowserTracker::default(),
            #[cfg(windows)]
            browser_status: "Not started".into(),
            #[cfg(windows)]
            browser_last_host: "No browser URL observed".into(),
            rule_label: String::new(),
            rule_target: String::new(),
            rule_kind: RuleTargetKind::ProcessName,
            rule_action: peacevault_core::RuleAction::Block,
            editing_rule_id: None,
            rule_error: None,
        };
        #[cfg(windows)]
        if app.security_configured {
            let mut locked_core = CoreEngine::new();
            let _ = locked_core.execute(Command::CompleteSetup);
            let _ = locked_core.execute(Command::Lock);
            app.core = locked_core;
        }
        app
    }
}

impl PeaceVaultApp {
    fn save_rule(&mut self) {
        let id = match self.editing_rule_id {
            Some(id) => id,
            None => match self.core.snapshot().rules.iter().map(|rule| rule.id).max() {
                Some(max_id) => match max_id.checked_add(1) {
                    Some(id) => id,
                    None => {
                        self.rule_error = Some("Rule ID space is exhausted.".into());
                        return;
                    }
                },
                None => 1,
            },
        };

        let existing_rules = self.core.snapshot().rules;
        if self.editing_rule_id.is_some() && !existing_rules.iter().any(|item| item.id == id) {
            self.rule_error = Some("The rule being edited no longer exists.".into());
            return;
        }
        let mut rule = match Rule::new(
            id,
            self.rule_label.trim(),
            self.rule_kind,
            self.rule_target.trim(),
            self.rule_action,
        ) {
            Ok(rule) => rule,
            Err(error) => {
                self.rule_error = Some(error.to_string());
                return;
            }
        };
        if let Some(existing) = existing_rules.iter().find(|item| item.id == id) {
            rule.enabled = existing.enabled;
        }

        #[cfg(windows)]
        {
            let mut next_rules = existing_rules.clone();
            if let Some(existing) = next_rules.iter_mut().find(|item| item.id == id) {
                *existing = rule.clone();
            } else {
                next_rules.push(rule.clone());
            }
            if !self.persist_rules(next_rules) {
                return;
            }
        }

        let command = if self.editing_rule_id.is_some() {
            Command::ReplaceRule(rule)
        } else {
            Command::AddRule(rule)
        };
        match self.core.execute(command) {
            Ok(_) => {
                self.rule_label.clear();
                self.rule_target.clear();
                self.editing_rule_id = None;
                self.rule_error = None;
            }
            Err(error) => self.rule_error = Some(error.to_string()),
        }
    }

    #[cfg(windows)]
    fn persist_rules(&mut self, rules: Vec<Rule>) -> bool {
        let Some(session) = self.security_session.as_mut() else {
            self.rule_error = Some("Unlock PeaceVault before changing persistent rules.".into());
            return false;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        match session.save_rules(rules, now) {
            Ok(()) => true,
            Err(error) => {
                self.rule_error = Some(format!("Could not save encrypted rules: {error}"));
                false
            }
        }
    }

    fn set_rule_enabled(&mut self, id: u64, enabled: bool) {
        #[cfg(windows)]
        {
            let mut next_rules = self.core.snapshot().rules;
            let Some(rule) = next_rules.iter_mut().find(|rule| rule.id == id) else {
                return;
            };
            rule.enabled = enabled;
            if !self.persist_rules(next_rules) {
                return;
            }
        }
        if let Err(error) = self.core.execute(Command::SetRuleEnabled { id, enabled }) {
            self.rule_error = Some(error.to_string());
        }
    }

    fn delete_rule(&mut self, id: u64) {
        #[cfg(windows)]
        {
            let mut next_rules = self.core.snapshot().rules;
            next_rules.retain(|rule| rule.id != id);
            if !self.persist_rules(next_rules) {
                return;
            }
        }
        if let Err(error) = self.core.execute(Command::RemoveRule(id)) {
            self.rule_error = Some(error.to_string());
            return;
        }
        if self.editing_rule_id == Some(id) {
            self.editing_rule_id = None;
            self.rule_label.clear();
            self.rule_target.clear();
        }
    }

    fn begin_edit_rule(&mut self, rule: &peacevault_core::Rule) {
        self.editing_rule_id = Some(rule.id);
        self.rule_label = rule.label.clone();
        self.rule_target = rule.target.clone();
        self.rule_kind = rule.target_kind;
        self.rule_action = rule.action;
        self.rule_error = None;
    }

    #[cfg(windows)]
    fn activate_security_session(&mut self, session: SecuritySession) {
        let stored_rules = session.config().rules.clone();
        let mut core = CoreEngine::new();
        let _ = core.execute(Command::CompleteSetup);
        for rule in stored_rules {
            if let Err(error) = core.execute(Command::AddRule(rule)) {
                self.rule_error = Some(format!("A stored rule could not be loaded: {error}"));
            }
        }
        self.core = core;
        self.security_session = Some(session);
        self.security_configured = true;
        self.security_message = "UNLOCKED // encrypted configuration loaded".into();
    }

    #[cfg(windows)]
    fn setup_security(&mut self) {
        let Some(path) = self.security_path.clone() else {
            self.security_message =
                "LOCALAPPDATA is unavailable; cannot resolve a safe configuration location.".into();
            return;
        };
        let pin = zeroize::Zeroizing::new(std::mem::take(&mut self.pin_input));
        let confirmation = zeroize::Zeroizing::new(std::mem::take(&mut self.pin_confirmation));
        if pin.as_bytes().len() < 6 || pin.as_bytes().len() > 128 {
            self.security_message = "Use a passphrase/PIN between 6 and 128 bytes.".into();
            return;
        }
        if pin.as_str() != confirmation.as_str() {
            self.security_message = "PIN confirmation does not match.".into();
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        match SecuritySession::setup(path, pin.as_bytes(), now) {
            Ok((session, setup)) => {
                self.recovery_codes = setup.recovery_codes;
                self.activate_security_session(*session);
                self.security_message =
                    "SETUP COMPLETE // save the one-time recovery codes below".into();
            }
            Err(error) => self.security_message = format!("SETUP FAILED // {error}"),
        }
    }

    #[cfg(windows)]
    fn unlock_security(&mut self) {
        let Some(path) = self.security_path.clone() else {
            self.security_message =
                "LOCALAPPDATA is unavailable; cannot resolve the configuration location.".into();
            return;
        };
        let pin = zeroize::Zeroizing::new(std::mem::take(&mut self.pin_input));
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        match SecuritySession::unlock(path, pin.as_bytes(), now) {
            Ok(UnlockResult::Authenticated(session)) => {
                self.activate_security_session(*session);
            }
            Ok(UnlockResult::Rejected { attempts_remaining }) => {
                self.security_message =
                    format!("ACCESS DENIED // {attempts_remaining} attempts remaining");
            }
            Ok(UnlockResult::LockedOut { until_unix }) => {
                self.security_message = format!("LOCKED OUT // retry after Unix time {until_unix}");
            }
            Err(error) => {
                self.security_message = format!("UNLOCK FAILED // {error}");
            }
        }
    }

    #[cfg(windows)]
    fn lock_security(&mut self) {
        self.security_session = None;
        let mut locked_core = CoreEngine::new();
        let _ = locked_core.execute(Command::CompleteSetup);
        let _ = locked_core.execute(Command::Lock);
        self.core = locked_core;
        self.rule_label.clear();
        self.rule_target.clear();
        self.editing_rule_id = None;
        for code in &mut self.recovery_codes {
            code.zeroize();
        }
        self.recovery_codes.clear();
        self.pin_input.zeroize();
        self.pin_confirmation.zeroize();
        self.security_message = "LOCKED // in-memory rules cleared".into();
    }

    #[cfg(windows)]
    fn acknowledge_recovery_codes(&mut self) {
        for code in &mut self.recovery_codes {
            code.zeroize();
        }
        self.recovery_codes.clear();
        self.security_message = "RECOVERY CODES ACKNOWLEDGED // keep them offline".into();
    }

    #[cfg(windows)]
    fn show_startup_gate(&mut self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(42.0);
                ui.heading(egui::RichText::new("PEACEVAULT").size(34.0).strong().color(egui::Color32::from_rgb(255, 196, 92)));
                ui.label(egui::RichText::new("PRIVATE ACCESS // SECURE VAULT").monospace().color(egui::Color32::from_rgb(197, 155, 125)));
                ui.add_space(24.0);
                ui.group(|ui| {
                    ui.set_min_width(430.0);
                    ui.set_max_width(520.0);
                    if !self.recovery_codes.is_empty() {
                        ui.heading("RECOVERY CODES");
                        ui.label("Your secure store has been created. Save these codes offline before continuing.");
                        ui.add_space(12.0);
                        for pair in self.recovery_codes.chunks(2) {
                            ui.horizontal(|ui| {
                                for code in pair {
                                    ui.add_sized([190.0, 30.0], egui::Label::new(
                                        egui::RichText::new(code).monospace().strong()
                                    ).selectable(true));
                                }
                            });
                        }
                        ui.add_space(12.0);
                        if ui.button(egui::RichText::new("[ I SAVED MY RECOVERY CODES ]").strong()).clicked() {
                            self.acknowledge_recovery_codes();
                        }
                    } else if self.security_configured {
                        ui.heading("WELCOME BACK");
                        ui.label("Enter your passphrase to unlock your encrypted configuration.");
                        ui.add_space(10.0);
                        ui.add_sized([360.0, 34.0], egui::TextEdit::singleline(&mut self.pin_input)
                            .password(true).hint_text("PIN / passphrase"));
                        ui.add_space(8.0);
                        if ui.button(egui::RichText::new("[ UNLOCK PEACEVAULT ]").strong()).clicked() {
                            self.unlock_security();
                        }
                    } else {
                        ui.heading("FIRST-TIME SETUP");
                        ui.label("Create your security PIN to initialize the vault.");
                        ui.label("Use 6–128 bytes. A longer passphrase is recommended.");
                        ui.add_space(10.0);
                        ui.add_sized([360.0, 34.0], egui::TextEdit::singleline(&mut self.pin_input)
                            .password(true).hint_text("Create PIN / passphrase"));
                        ui.add_sized([360.0, 34.0], egui::TextEdit::singleline(&mut self.pin_confirmation)
                            .password(true).hint_text("Confirm PIN / passphrase"));
                        ui.add_space(8.0);
                        if ui.button(egui::RichText::new("[ CREATE SECURE VAULT ]").strong()).clicked() {
                            self.setup_security();
                        }
                    }
                    ui.separator();
                    ui.label(egui::RichText::new(&self.security_message).monospace());
                });
                ui.add_space(18.0);
                ui.label(egui::RichText::new("Keyboard: Tab to move between fields · Enter to activate").small().color(egui::Color32::from_rgb(197, 155, 125)));
            });
        });
    }

    #[cfg(windows)]
    fn handle_process_change(&mut self, change: peacevault_monitor::ProcessChange) {
        let kind = match change.kind {
            peacevault_monitor::ProcessChangeKind::Started => MonitorEventKind::ProcessStarted,
            peacevault_monitor::ProcessChangeKind::Exited => MonitorEventKind::ProcessExited,
        };
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let correlation_id = Some(
            ((change.process.identity.pid as u128) << 64)
                | change.process.identity.creation_time_100ns as u128,
        );
        let mut targets = vec![ObservedTarget::new(
            RuleTargetKind::ProcessName,
            change.process.name.clone(),
        )];
        if let Some(path) = change.process.executable_path.as_ref() {
            targets.push(ObservedTarget::new(
                RuleTargetKind::ExecutablePath,
                path.clone(),
            ));
        }
        for target in targets {
            let event = MonitorEvent {
                id: self.next_event_id,
                occurred_at_unix_ms: timestamp,
                source: MonitorSource::Process,
                kind,
                correlation_id,
                target,
            };
            self.next_event_id = self.next_event_id.saturating_add(1);
            let _ = self.event_queue.push(event.clone());
            self.last_event = format!("{:?}: {}", event.kind, event.target.value);
        }
        while let Some(queued_event) = self.event_queue.pop() {
            self.matched_rule_count = self
                .matched_rule_count
                .saturating_add(self.core.evaluate_event(&queued_event).len());
        }
    }

    #[cfg(windows)]
    fn start_process_monitor(&mut self) {
        if self.process_monitor.is_some() {
            return;
        }
        let result = ProcessMonitorService::start(
            PollingConfig {
                interval: Duration::from_secs(2),
                max_backoff: Duration::from_secs(60),
            },
            || {
                peacevault_windows::enumerate_processes().map(|snapshot| {
                    peacevault_monitor::ProcessPollResult {
                        processes: snapshot.processes,
                        inaccessible_count: snapshot.inaccessible_count,
                    }
                })
            },
        );
        match result {
            Ok((service, receiver)) => {
                self.process_monitor = Some(service);
                self.process_receiver = Some(receiver);
                self.process_monitor_status = "Starting".into();
                self.monitor_error = None;
            }
            Err(error) => self.monitor_error = Some(error.to_string()),
        }
    }

    #[cfg(windows)]
    fn stop_process_monitor(&mut self) {
        if let Some(mut service) = self.process_monitor.take() {
            service.stop();
        }
        self.process_receiver = None;
        self.process_monitor_status = "Stopped".into();
    }

    #[cfg(windows)]
    fn start_explorer_monitor(&mut self) {
        if self.explorer_monitor.is_some() {
            return;
        }
        match peacevault_windows::ExplorerMonitorService::start(Duration::from_secs(2)) {
            Ok((service, receiver)) => {
                self.explorer_monitor = Some(service);
                self.explorer_receiver = Some(receiver);
                self.explorer_status = "Starting".into();
                self.explorer_tracker.clear();
                self.monitor_error = None;
            }
            Err(error) => self.monitor_error = Some(error.to_string()),
        }
    }

    #[cfg(windows)]
    fn stop_explorer_monitor(&mut self) {
        if let Some(mut service) = self.explorer_monitor.take() {
            service.stop();
        }
        self.explorer_receiver = None;
        self.explorer_tracker.clear();
        self.explorer_window_count = 0;
        self.explorer_status = "Stopped".into();
    }

    #[cfg(windows)]
    fn handle_explorer_change(&mut self, change: peacevault_monitor::ExplorerChange) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let correlation_id = Some(
            ((change.identity.process_id as u128) << 64)
                | change.identity.process_creation_time_100ns as u128,
        );
        let event = MonitorEvent {
            id: self.next_event_id,
            occurred_at_unix_ms: timestamp,
            source: MonitorSource::Explorer,
            kind: MonitorEventKind::ExplorerChanged,
            correlation_id,
            target: ObservedTarget::new(RuleTargetKind::FolderPath, change.folder_path),
        };
        self.next_event_id = self.next_event_id.saturating_add(1);
        let _ = self.event_queue.push(event.clone());
        self.last_event = format!("Explorer folder: {}", event.target.value);
        while let Some(queued_event) = self.event_queue.pop() {
            self.matched_rule_count = self
                .matched_rule_count
                .saturating_add(self.core.evaluate_event(&queued_event).len());
        }
    }

    #[cfg(windows)]
    fn drain_explorer_messages(&mut self) {
        let messages: Vec<_> = self
            .explorer_receiver
            .as_ref()
            .map(|receiver| receiver.try_iter().collect())
            .unwrap_or_default();
        for message in messages {
            match message {
                peacevault_windows::ExplorerMonitorMessage::Snapshot(observations) => {
                    self.explorer_window_count = observations.len();
                    self.explorer_status = "Healthy".into();
                    let changes = self.explorer_tracker.update(observations);
                    for change in changes {
                        self.handle_explorer_change(change);
                    }
                }
                peacevault_windows::ExplorerMonitorMessage::Degraded(error) => {
                    self.explorer_status = "Degraded".into();
                    self.monitor_error = Some(error);
                }
                peacevault_windows::ExplorerMonitorMessage::Stopped => {
                    self.explorer_status = "Stopped".into();
                }
            }
        }
    }

    #[cfg(windows)]
    fn start_browser_monitor(&mut self) {
        if self.browser_monitor.is_some() {
            return;
        }
        match peacevault_windows::BrowserMonitorService::start(Duration::from_secs(2)) {
            Ok((service, receiver)) => {
                self.browser_monitor = Some(service);
                self.browser_receiver = Some(receiver);
                self.browser_tracker.clear();
                self.browser_status = "Starting".into();
                self.monitor_error = None;
            }
            Err(error) => self.monitor_error = Some(error.to_string()),
        }
    }

    #[cfg(windows)]
    fn stop_browser_monitor(&mut self) {
        if let Some(mut service) = self.browser_monitor.take() {
            service.stop();
        }
        self.browser_receiver = None;
        self.browser_tracker.clear();
        self.browser_status = "Stopped".into();
    }

    #[cfg(windows)]
    fn handle_browser_change(&mut self, change: peacevault_monitor::BrowserChange) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let correlation_id = Some(
            ((change.identity.process_id as u128) << 64)
                | change.identity.process_creation_time_100ns as u128,
        );
        let event = MonitorEvent {
            id: self.next_event_id,
            occurred_at_unix_ms: timestamp,
            source: MonitorSource::Browser,
            kind: MonitorEventKind::BrowserNavigated,
            correlation_id,
            target: ObservedTarget::new(RuleTargetKind::BrowserHost, change.hostname.clone()),
        };
        self.next_event_id = self.next_event_id.saturating_add(1);
        let _ = self.event_queue.push(event.clone());
        self.browser_last_host = format!("{} · {}", change.browser, change.hostname);
        self.last_event = format!("Browser host: {}", change.hostname);
        while let Some(queued_event) = self.event_queue.pop() {
            self.matched_rule_count = self
                .matched_rule_count
                .saturating_add(self.core.evaluate_event(&queued_event).len());
        }
    }

    #[cfg(windows)]
    fn drain_browser_messages(&mut self) {
        let messages: Vec<_> = self
            .browser_receiver
            .as_ref()
            .map(|receiver| receiver.try_iter().collect())
            .unwrap_or_default();
        for message in messages {
            match message {
                peacevault_windows::BrowserMonitorMessage::Snapshot(observation) => {
                    self.browser_status = "Healthy".into();
                    self.browser_last_host =
                        format!("{} · {}", observation.browser, observation.hostname);
                    let change = self.browser_tracker.update(Some(observation));
                    if let Some(change) = change {
                        self.handle_browser_change(change);
                    }
                }
                peacevault_windows::BrowserMonitorMessage::NoSupportedBrowser => {
                    self.browser_status = "Waiting for supported browser".into();
                }
                peacevault_windows::BrowserMonitorMessage::Degraded(error) => {
                    self.browser_status = "Degraded".into();
                    self.monitor_error = Some(error);
                }
                peacevault_windows::BrowserMonitorMessage::Stopped => {
                    self.browser_status = "Stopped".into()
                }
            }
        }
    }

    #[cfg(windows)]
    fn drain_process_messages(&mut self) {
        let messages: Vec<_> = self
            .process_receiver
            .as_ref()
            .map(|receiver| receiver.try_iter().collect())
            .unwrap_or_default();
        for message in messages {
            match message {
                ProcessMonitorMessage::Changes {
                    changes,
                    inaccessible_count,
                } => {
                    self.inaccessible_count = inaccessible_count;
                    self.process_monitor_status = "Healthy".into();
                    for change in changes {
                        self.handle_process_change(change);
                    }
                }
                ProcessMonitorMessage::Healthy { inaccessible_count } => {
                    self.inaccessible_count = inaccessible_count;
                    self.process_monitor_status = "Healthy".into();
                }
                ProcessMonitorMessage::Degraded {
                    consecutive_failures,
                    ..
                } => {
                    self.process_monitor_status =
                        format!("Degraded ({consecutive_failures} failures)");
                }
                ProcessMonitorMessage::Stopped => self.process_monitor_status = "Stopped".into(),
            }
        }
    }
}

impl PeaceVaultApp {
    fn show_overview(&mut self, ui: &mut egui::Ui) {
        let rules = self.core.snapshot().rules;
        ui.columns(2, |columns| {
            terminal_panel(&mut columns[0], "PROTECTED ITEMS", |ui| {
                ui.horizontal(|ui| {
                    ui.strong("STATUS");
                    ui.add_space(18.0);
                    ui.strong("TYPE / NAME");
                    ui.add_space(24.0);
                    ui.strong("TARGET");
                });
                ui.separator();
                if rules.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("No protected items yet").strong());
                        ui.label(egui::RichText::new("Add an app, folder, or website rule to get started.")
                            .color(egui::Color32::from_rgb(197, 155, 125)));
                    });
                }
                for rule in rules.iter().take(14) {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(if rule.enabled { "● ON" } else { "○ OFF" })
                            .color(if rule.enabled { egui::Color32::from_rgb(255, 188, 64) } else { egui::Color32::from_rgb(197, 155, 125) }));
                        ui.label(egui::RichText::new(format!("{:?}", rule.target_kind)).strong());
                        ui.label(rule.label.clone());
                    });
                    ui.add(egui::Label::new(egui::RichText::new(format!("   {}", rule.target))
                        .color(egui::Color32::from_rgb(197, 155, 125))).wrap());
                    ui.separator();
                }
                if rules.len() > 14 {
                    ui.label(format!("+ {} more item(s)", rules.len() - 14));
                }
                ui.label(egui::RichText::new("Rules are saved policies; enforcement is not implemented yet.")
                    .small().color(egui::Color32::from_rgb(255, 190, 90)));
            });
            terminal_panel(&mut columns[1], "QUICK ACTIONS", |ui| {
                let actions = [
                    ("Add / Manage Rules", AppSection::Rules),
                    ("Monitoring", AppSection::Monitoring),
                    ("Security / PIN", AppSection::Protection),
                    ("Activity History", AppSection::Activity),
                    ("Security Information", AppSection::Security),
                    ("Notifications", AppSection::Notifications),
                    ("Application Settings", AppSection::Settings),
                ];
                for (label, section) in actions {
                    if ui.add_sized([ui.available_width(), 36.0], egui::Button::new(
                        egui::RichText::new(label).strong()
                    )).clicked() {
                        self.active_section = section;
                    }
                    ui.add_space(5.0);
                }
                #[cfg(windows)]
                if self.security_session.is_some()
                    && ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Lock PeaceVault")).clicked()
                {
                    self.lock_security();
                }
            });
        });
        ui.add_space(10.0);
        terminal_panel(ui, "VAULT STATUS", |ui| {
            ui.columns(3, |cells| {
                cells[0].label(egui::RichText::new("APPLICATION").small().color(egui::Color32::from_rgb(197, 155, 125)));
                cells[0].heading(egui::RichText::new("ONLINE").color(egui::Color32::from_rgb(255, 188, 64)));
                cells[1].label(egui::RichText::new("PROTECTION RULES").small().color(egui::Color32::from_rgb(197, 155, 125)));
                cells[1].heading(rules.len().to_string());
                cells[2].label(egui::RichText::new("POLICY MATCHES").small().color(egui::Color32::from_rgb(197, 155, 125)));
                cells[2].heading(self.matched_rule_count.to_string());
            });
            ui.separator();
            #[cfg(windows)]
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("PROCESS: {}", self.process_monitor_status));
                ui.separator();
                ui.label(format!("EXPLORER: {}", self.explorer_status));
                ui.separator();
                ui.label(format!("BROWSER: {}", self.browser_status));
            });
            #[cfg(not(windows))]
            ui.label("Windows monitoring is unavailable on this platform.");
            ui.label(egui::RichText::new(format!("LATEST EVENT: {}", self.last_event))
                .color(egui::Color32::from_rgb(197, 155, 125)));
        });
    }

    fn show_protection(&mut self, ui: &mut egui::Ui) {
        #[cfg(windows)]
        terminal_panel(ui, "PIN AUTHENTICATION", |ui| {
            if self.security_session.is_some() {
                ui.monospace(" [ SESSION: UNLOCKED ]");
                ui.monospace(" Your encrypted configuration is open in this process.");
                if self.recovery_codes.is_empty()
                    && ui
                        .button(egui::RichText::new("[ LOCK PEACEVAULT ]").monospace())
                        .clicked()
                {
                    self.lock_security();
                }
                if !self.recovery_codes.is_empty() {
                    ui.monospace(" Save and acknowledge the recovery codes before locking.");
                }
            } else if self.security_configured {
                ui.monospace(" [ SESSION: LOCKED ]");
                ui.label("Enter your PIN or passphrase to unlock the encrypted configuration.");
                ui.add(
                    egui::TextEdit::singleline(&mut self.pin_input)
                        .password(true)
                        .hint_text("PIN / passphrase")
                        .desired_width(280.0),
                );
                if ui
                    .button(egui::RichText::new("[ UNLOCK ]").monospace())
                    .clicked()
                {
                    self.unlock_security();
                }
            } else {
                ui.monospace(" [ FIRST-RUN SETUP ]");
                ui.label("Create a passphrase of 6–128 bytes. A longer passphrase is recommended.");
                ui.add(
                    egui::TextEdit::singleline(&mut self.pin_input)
                        .password(true)
                        .hint_text("New PIN / passphrase")
                        .desired_width(280.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.pin_confirmation)
                        .password(true)
                        .hint_text("Confirm PIN / passphrase")
                        .desired_width(280.0),
                );
                if ui
                    .button(egui::RichText::new("[ CREATE SECURE STORE ]").monospace())
                    .clicked()
                {
                    self.setup_security();
                }
            }
            ui.separator();
            ui.monospace(format!(" STATUS: {}", self.security_message));
            if !self.recovery_codes.is_empty() {
                ui.separator();
                ui.colored_label(
                    egui::Color32::from_rgb(255, 210, 100),
                    "IMPORTANT: These recovery codes are shown once. Save them somewhere offline.",
                );
                for pair in self.recovery_codes.chunks(2) {
                    ui.horizontal(|ui| {
                        for code in pair {
                            ui.add(
                                egui::Label::new(egui::RichText::new(code).monospace())
                                    .selectable(true),
                            );
                        }
                    });
                }
                if ui
                    .button(egui::RichText::new("[ I SAVED MY RECOVERY CODES ]").monospace())
                    .clicked()
                {
                    self.acknowledge_recovery_codes();
                }
            }
        });
        #[cfg(not(windows))]
        terminal_panel(ui, "PIN AUTHENTICATION", |ui| {
            ui.monospace(" PIN setup and DPAPI storage are available only on Windows.");
        });
    }

    fn show_monitoring(&mut self, ui: &mut egui::Ui) {
        terminal_panel(ui, "PROCESS MONITOR", |ui| {
            #[cfg(windows)]
            {
                ui.monospace(format!(" STATE: {}", self.process_monitor_status));
                ui.monospace(format!(
                    " INACCESSIBLE PROCESSES: {}",
                    self.inaccessible_count
                ));
                ui.horizontal(|ui| {
                    if self.process_monitor.is_none()
                        && ui
                            .button(egui::RichText::new("[ START ]").monospace())
                            .clicked()
                    {
                        self.start_process_monitor();
                    }
                    if self.process_monitor.is_some()
                        && ui
                            .button(egui::RichText::new("[ STOP ]").monospace())
                            .clicked()
                    {
                        self.stop_process_monitor();
                    }
                });
            }
            #[cfg(not(windows))]
            ui.monospace(" Windows process enumeration is unavailable.");
        });
        ui.add_space(8.0);
        terminal_panel(ui, "EXPLORER MONITOR", |ui| {
            #[cfg(windows)]
            {
                ui.monospace(format!(" STATE: {}", self.explorer_status));
                ui.monospace(format!(" TRACKED WINDOWS: {}", self.explorer_window_count));
                ui.horizontal(|ui| {
                    if self.explorer_monitor.is_none()
                        && ui
                            .button(egui::RichText::new("[ START ]").monospace())
                            .clicked()
                    {
                        self.start_explorer_monitor();
                    }
                    if self.explorer_monitor.is_some()
                        && ui
                            .button(egui::RichText::new("[ STOP ]").monospace())
                            .clicked()
                    {
                        self.stop_explorer_monitor();
                    }
                });
            }
            #[cfg(not(windows))]
            ui.monospace(" Explorer COM monitoring is unavailable.");
        });
        ui.add_space(8.0);
        terminal_panel(ui, "BROWSER HOST MONITOR", |ui| {
            #[cfg(windows)]
            {
                ui.monospace(format!(" STATE: {}", self.browser_status));
                ui.monospace(format!(" LAST HOST: {}", self.browser_last_host));
                ui.horizontal(|ui| {
                    if self.browser_monitor.is_none()
                        && ui
                            .button(egui::RichText::new("[ START ]").monospace())
                            .clicked()
                    {
                        self.start_browser_monitor();
                    }
                    if self.browser_monitor.is_some()
                        && ui
                            .button(egui::RichText::new("[ STOP ]").monospace())
                            .clicked()
                    {
                        self.stop_browser_monitor();
                    }
                });
            }
            #[cfg(not(windows))]
            ui.monospace(" Browser UI Automation is unavailable.");
        });
        if let Some(error) = &self.monitor_error {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("MONITOR ERROR: {error}"));
        }
        ui.add_space(8.0);
        ui.monospace(" All observers are opt-in and read-only. No blocking or enforcement occurs.");
    }

    fn show_rules(&mut self, ui: &mut egui::Ui) {
        #[cfg(windows)]
        let can_edit = self.security_session.is_some();
        #[cfg(not(windows))]
        let can_edit = true;

        terminal_panel(ui, "RULE EDITOR", |ui| {
            #[cfg(windows)]
            if !can_edit {
                ui.colored_label(egui::Color32::from_rgb(255, 190, 90),
                    "LOCKED: unlock PeaceVault in the Protection panel before editing persistent rules.");
            }
            ui.add_enabled_ui(can_edit, |ui| {
                egui::Grid::new("ascii_rule_editor")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.monospace("NAME");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.rule_label)
                                .hint_text("Rule label")
                                .desired_width(300.0),
                        );
                        ui.end_row();
                        ui.monospace("TYPE");
                        egui::ComboBox::from_id_salt("ascii_rule_kind")
                            .selected_text(match self.rule_kind {
                                RuleTargetKind::ProcessName => "Process name",
                                RuleTargetKind::ExecutablePath => "Executable path",
                                RuleTargetKind::FolderPath => "Folder path",
                                RuleTargetKind::BrowserHost => "Browser hostname",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.rule_kind,
                                    RuleTargetKind::ProcessName,
                                    "Process name",
                                );
                                ui.selectable_value(
                                    &mut self.rule_kind,
                                    RuleTargetKind::ExecutablePath,
                                    "Executable path",
                                );
                                ui.selectable_value(
                                    &mut self.rule_kind,
                                    RuleTargetKind::FolderPath,
                                    "Folder path",
                                );
                                ui.selectable_value(
                                    &mut self.rule_kind,
                                    RuleTargetKind::BrowserHost,
                                    "Browser hostname",
                                );
                            });
                        ui.end_row();
                        ui.monospace("TARGET");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.rule_target)
                                .hint_text(match self.rule_kind {
                                    RuleTargetKind::ProcessName => "game.exe",
                                    RuleTargetKind::ExecutablePath => r"C:\Games\game.exe",
                                    RuleTargetKind::FolderPath => r"C:\Private",
                                    RuleTargetKind::BrowserHost => "example.com",
                                })
                                .desired_width(300.0),
                        );
                        ui.end_row();
                        ui.monospace("ACTION");
                        egui::ComboBox::from_id_salt("ascii_rule_action")
                            .selected_text(match self.rule_action {
                                RuleAction::Block => "Block (not enforced)",
                                RuleAction::Notify => "Notify",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.rule_action,
                                    RuleAction::Block,
                                    "Block (not enforced)",
                                );
                                ui.selectable_value(
                                    &mut self.rule_action,
                                    RuleAction::Notify,
                                    "Notify",
                                );
                            });
                        ui.end_row();
                    });
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(if self.editing_rule_id.is_some() {
                                "[ SAVE CHANGES ]"
                            } else {
                                "[ ADD RULE ]"
                            })
                            .monospace(),
                        )
                        .clicked()
                    {
                        self.save_rule();
                    }
                    if self.editing_rule_id.is_some()
                        && ui
                            .button(egui::RichText::new("[ CANCEL ]").monospace())
                            .clicked()
                    {
                        self.editing_rule_id = None;
                        self.rule_label.clear();
                        self.rule_target.clear();
                        self.rule_error = None;
                    }
                });
            });
            if let Some(error) = &self.rule_error {
                ui.colored_label(egui::Color32::LIGHT_RED, format!("ERROR: {error}"));
            }
        });
        ui.add_space(8.0);
        terminal_panel(ui, "SAVED RULES", |ui| {
            let rules = self.core.snapshot().rules;
            if rules.is_empty() {
                ui.monospace(" [ EMPTY ] no rules configured");
            }
            for rule in rules {
                ui.horizontal_wrapped(|ui| {
                    let mut enabled = rule.enabled;
                    let response = ui.add_enabled(
                        can_edit,
                        egui::Checkbox::new(
                            &mut enabled,
                            egui::RichText::new(if rule.enabled { "[ON]" } else { "[OFF]" })
                                .monospace(),
                        ),
                    );
                    if response.changed() {
                        self.set_rule_enabled(rule.id, enabled);
                    }
                    ui.monospace(format!(
                        "{} :: {:?} :: {} :: {:?}",
                        rule.label, rule.target_kind, rule.target, rule.action
                    ));
                    if ui
                        .add_enabled(
                            can_edit,
                            egui::Button::new(egui::RichText::new("[EDIT]").monospace()),
                        )
                        .clicked()
                    {
                        self.begin_edit_rule(&rule);
                    }
                    if ui
                        .add_enabled(
                            can_edit,
                            egui::Button::new(egui::RichText::new("[DEL]").monospace()),
                        )
                        .clicked()
                    {
                        self.delete_rule(rule.id);
                    }
                });
            }
        });
        ui.add_space(6.0);
        ui.monospace(
            " RULE ACTIONS ARE POLICY LABELS ONLY. NO PROCESS, FOLDER OR WEBSITE IS BLOCKED.",
        );
    }

    fn show_activity(&mut self, ui: &mut egui::Ui) {
        terminal_panel(ui, "LIVE ACTIVITY", |ui| {
            ui.monospace(format!(" LAST EVENT: {}", self.last_event));
            ui.monospace(format!(" POLICY MATCHES: {}", self.matched_rule_count));
            ui.monospace(format!(" QUEUE DEPTH: {}", self.event_queue.len()));
            ui.monospace(format!(
                " DROPPED EVENTS: {}",
                self.event_queue.dropped_count()
            ));
            ui.separator();
            ui.monospace(" This is live in-memory telemetry only.");
            ui.monospace(" Durable event history has not been implemented.");
        });
    }

    fn show_security(&mut self, ui: &mut egui::Ui) {
        terminal_panel(ui, "SECURITY MODEL", |ui| {
            ui.monospace(" ENCRYPTION : AES-256-GCM");
            ui.monospace(" KEY WRAP   : Windows DPAPI / current user");
            ui.monospace(" PIN HASH   : Argon2id");
            ui.monospace(" LOCKOUT    : 3 failed attempts / 6 hours");
            ui.monospace(" RECOVERY   : 8 one-time 128-bit codes");
            ui.separator();
            ui.monospace(
                " The PIN gates the app session; it is not used to derive the encryption key.",
            );
            ui.monospace(" DPAPI protects the data key for the current Windows user.");
            ui.monospace(" Local administrators and malware in the same user session are outside the protection guarantee.");
            if ui
                .button(egui::RichText::new("[ OPEN PIN / RECOVERY ]").monospace())
                .clicked()
            {
                self.active_section = AppSection::Protection;
            }
        });
    }

    fn show_notifications(&mut self, ui: &mut egui::Ui) {
        terminal_panel(ui, "NOTIFICATION OUTPUT", |ui| {
            ui.monospace(" [ DISABLED ] notification delivery is not implemented yet.");
            ui.monospace(" No webhook requests or background network activity are performed.");
        });
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        terminal_panel(ui, "APPLICATION SETTINGS", |ui| {
            ui.monospace(" INTERFACE ........ ASCII / MONOSPACE TERMINAL");
            ui.monospace(" MONITORING ....... MANUAL OPT-IN");
            ui.monospace(" ACTIVITY HISTORY . IN-MEMORY ONLY");
            ui.monospace(" AUTO START ....... NOT CONNECTED");
            ui.monospace(" SHELL INTEGRATION  NOT CONNECTED");
            ui.separator();
            ui.monospace(
                " Settings are not exposed as editable controls until persistence is wired.",
            );
        });
    }
}

#[cfg(windows)]
impl Drop for PeaceVaultApp {
    fn drop(&mut self) {
        self.pin_input.zeroize();
        self.pin_confirmation.zeroize();
        for code in &mut self.recovery_codes {
            code.zeroize();
        }
    }
}

impl eframe::App for PeaceVaultApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(19, 8, 8);
        visuals.window_fill = egui::Color32::from_rgb(35, 13, 13);
        visuals.extreme_bg_color = egui::Color32::from_rgb(14, 5, 5);
        visuals.override_text_color = Some(egui::Color32::from_rgb(255, 242, 214));
        visuals.selection.bg_fill = egui::Color32::from_rgb(88, 36, 28);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(53, 22, 18);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(80, 32, 24);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(110, 48, 28);
        visuals.hyperlink_color = egui::Color32::from_rgb(255, 196, 92);
        context.set_visuals(visuals);

        #[cfg(windows)]
        self.drain_process_messages();
        #[cfg(windows)]
        self.drain_explorer_messages();
        #[cfg(windows)]
        self.drain_browser_messages();

        // The original app's first-run PIN setup was a dedicated startup dialog.
        // Keep setup/unlock and one-time recovery-code acknowledgement ahead of the dashboard.
        #[cfg(windows)]
        if self.security_session.is_none() || !self.recovery_codes.is_empty() {
            self.show_startup_gate(context);
            return;
        }

        // Use egui's spatial focus graph for directional keyboard navigation.
        // Arrow keys cycle the main navigation when no text field is being edited.
        // egui 0.31 does not expose a public spatial-focus movement API.
        if !context.wants_keyboard_input() {
            let delta = context.input(|input| {
                if input.key_pressed(egui::Key::ArrowDown)
                    || input.key_pressed(egui::Key::ArrowRight)
                {
                    Some(1_isize)
                } else if input.key_pressed(egui::Key::ArrowUp)
                    || input.key_pressed(egui::Key::ArrowLeft)
                {
                    Some(-1_isize)
                } else {
                    None
                }
            });
            if let Some(delta) = delta {
                let current = AppSection::ALL
                    .iter()
                    .position(|(section, _)| *section == self.active_section)
                    .unwrap_or(0);
                let next =
                    (current as isize + delta).rem_euclid(AppSection::ALL.len() as isize) as usize;
                self.active_section = AppSection::ALL[next].0;
            }
        }

        egui::TopBottomPanel::top("ascii_header").show(context, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.heading(
                        egui::RichText::new("PEACEVAULT")
                            .size(26.0)
                            .strong()
                            .color(egui::Color32::from_rgb(255, 196, 92)),
                    );
                    ui.monospace(" PRIVATE ACCESS // PROTECTION CONSOLE");
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.monospace(" [ PEACEVAULT CONSOLE ]");
                    ui.monospace(" BUILD: RUST");
                    #[cfg(windows)]
                    ui.monospace(format!(
                        " AUTH: {}",
                        if self.security_session.is_some() {
                            "UNLOCKED"
                        } else {
                            "LOCKED"
                        }
                    ));
                    #[cfg(not(windows))]
                    ui.monospace(" AUTH: WINDOWS ONLY");
                });
            });
        });

        egui::SidePanel::left("ascii_navigation")
            .resizable(false)
            .default_width(190.0)
            .show(context, |ui| {
                ui.add_space(8.0);
                ui.monospace("+--[ NAVIGATION ]--+");
                ui.separator();
                let needs_initial_focus = context.memory(|memory| memory.focused().is_none());
                for (section, label) in AppSection::ALL {
                    let response = ui.selectable_label(
                        self.active_section == section,
                        egui::RichText::new(label).monospace(),
                    );
                    if section == AppSection::Overview && needs_initial_focus {
                        response.request_focus();
                    }
                    if response.clicked() || response.has_focus() {
                        self.active_section = section;
                    }
                }
                ui.separator();
                ui.monospace("+--[ SYSTEM ]--+");
                ui.monospace(" APP ........ ONLINE");
                ui.monospace(format!(
                    " RULES ...... {}",
                    self.core.snapshot().rules.len()
                ));
                ui.monospace(format!(" MATCHES .... {}", self.matched_rule_count));
                ui.add_space(12.0);
                if ui
                    .button(egui::RichText::new("[ HOME ]").monospace())
                    .clicked()
                {
                    self.active_section = AppSection::Overview;
                }
            });

        egui::CentralPanel::default().show(context, |ui| {
            ui.add_space(8.0);
            ui.monospace(format!("ROOT / PEACEVAULT / {:?}", self.active_section));
            ui.separator();
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| match self.active_section {
                    AppSection::Overview => self.show_overview(ui),
                    AppSection::Protection => self.show_protection(ui),
                    AppSection::Monitoring => self.show_monitoring(ui),
                    AppSection::Rules => self.show_rules(ui),
                    AppSection::Activity => self.show_activity(ui),
                    AppSection::Security => self.show_security(ui),
                    AppSection::Notifications => self.show_notifications(ui),
                    AppSection::Settings => self.show_settings(ui),
                });
        });

        egui::TopBottomPanel::bottom("ascii_footer").show(context, |ui| {
            ui.horizontal(|ui| {
                ui.monospace(" PEACEVAULT // SECURE CONSOLE");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.monospace(" [ARROWS] MOVE FOCUS // ENTER SELECT");
                });
            });
        });

        #[cfg(windows)]
        if self.process_monitor.is_some()
            || self.explorer_monitor.is_some()
            || self.browser_monitor.is_some()
        {
            context.request_repaint_after(Duration::from_millis(200));
        }
    }
}

fn terminal_panel(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.group(|ui| {
        ui.monospace(format!("+--[ {title} ]"));
        ui.separator();
        add_contents(ui);
        ui.separator();
        ui.monospace("+--------------------------------------------------------------+");
    });
}
