//! ESC-Treiber-Modul.
//!
//! Die eigentliche Software-Steuerung gibt Geschwindigkeitswerte
//! auf einer abstrahierten Skala an. Dieser Treiber ruft
//! weitere Funktionen auf, um jenen abstrahierten Wert in
//! einen entsprechenden Duty-Cycle umzuwandeln und gibt diesen
//! über einen LEDC-Kanal aus.

// Importiert benötigte Elemente aus der esp_hal-Bibliothek
use esp_hal::ledc::{
    channel::{Channel, ChannelHW},
    LowSpeed,
};

// Importiert benötigte Elemente aus den restlichen Dateien
// des ESC-Treibers
use super::config::COMMAND_TIMEOUT_MS;
use super::speed::Speed;
use super::state::{State, StateMachine};
use crate::drivers::pwm::us_to_duty;

/// Treiber für den ESC an einem LEDC-Kanal. Der Kanal und
/// Timer müssen vorher angelegt und konfiguriert werden.
///
/// RUST:    Die Lebensdauer 'd stellt sicher, dass der Kanal
/// mindestens so lange lebt wie dieser Treiber, um
/// Speicherfehler zu vermeiden.
pub struct Esc<'d> {
    /// LEDC-Kanal
    channel: Channel<'d, LowSpeed>,

    /// Zustandsautomat (siehe ./state.rs)
    state_machine: StateMachine,

    /// Zuletzt vorgegebene Geschwindigkeit
    target: Speed,

    /// Zeitpunkt des letzten Befehls
    last_command_ms: u64,
}

impl<'d> Esc<'d> {

    /// Erzeugt eine neue Esc-Instanz. Zu Beginn wird die
    /// Neutralstellung ausgegeben, damit sofort ein
    /// Signal am ESC anliegt.
    pub fn new(channel: Channel<'d, LowSpeed>, now_ms: u64) -> Self {

        let mut esc = Self {

            channel,
            state_machine: StateMachine::new(now_ms),
            target: Speed::ZERO,
            last_command_ms: now_ms,

        };

        // Führt eine Aktualisierung aus
        esc.update(now_ms);
        esc
    }

    /// Neue Geschwindigkeit, die beim nächsten
    /// Esc-Update umgesetzt wird. 
    pub fn set_speed(&mut self, speed: Speed, now_ms: u64) {
        self.target = speed;
        self.last_command_ms = now_ms;
    }

    /// Ist-Update
    pub fn update(&mut self, now_ms: u64) {

        // Um unkontrollierte Fahrten bei Signalverlust und internen
        // Fehlern zu vermeiden, wird die Geschwindigkeit auf die
        // Neutralstellung gesetzt, sobald ein Befehl zu lange
        // zurückliegt. Der genaue Wert für "zu lange" ist in der
        // ./config.rs definiert.
        let target = if now_ms.saturating_sub(self.last_command_ms) > COMMAND_TIMEOUT_MS {
            Speed::ZERO
        } else {
            self.target
        };

        // Der Zustandsautomat berechnet aus der Geschwindigkeitsvorgabe
        // die Pulsbreite. Diese wird anschließend über die ../pwm.rs
        // in einen Duty-Cycle um, welcher in das Hardware-Register
        // geschrieben wird.
        let pulse_us = self.state_machine.update(target, now_ms);
        self.channel.set_duty_hw(us_to_duty(pulse_us));
    }

    /// Gibt den aktuellen Zustand des Automaten aus.
    pub fn state(&self) -> State {
        self.state_machine.state()
    }
}
