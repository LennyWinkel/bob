//! Zustandsautomat des ESC.
//!
//! Diesem Modul werden bei jedem Aufruf die gewünschte Geschwindigkeit und
//! die aktuelle Zeit übergeben und liefert die Pulsbreite an den ESC in
//! Mikrosekunden zurück.

// Bindet die in der config.rs definierten Konstanten ein.
use super::config::{
    ARMING_MS, BRAKE_HOLD_MS, BRAKE_US, BRAKE_NEUTRAL_TIMEOUT_MS, DEADBAND_PERMILLE, FORWARD_MAX_US, FORWARD_MIN_US, NEUTRAL_HOLD_MS, NEUTRAL_US, REVERSE_MAX_US, REVERSE_MIN_US,
};
use super::speed::Speed;

/// Definiert die möglichen Zustände des ESC.
///
/// `since_ms` speichert die Zeit, seit der derjenige
/// Zustand aktiv ist. Dadurch kann später festgestellt
/// werden, wie lange ein Zustand bereits aktiv ist und
/// wann dieser umgeschaltet werden muss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Initialisierung
    ///
    /// Der ESC erwartet in den ersten Sekunden des
    /// Betriebs ein anliegendes PWM-Signal in der
    /// Neutralstellung. In dieser Zeit
    /// werden weitere Befehle ignoriert, um die
    /// Funktionsfähigkeit des ESC zu gewährleisten.
    Arming { since_ms: u64 },

    /// Neutralstellung
    ///
    /// Gibt die Neutralstellung aus, was einem
    /// Ruhezustand des Motors entspricht.
    Neutral,

    /// Vorwärtsfahrt
    Forward,

    /// Bremsphase
    ///
    /// Wird auch als erster Impuls bei
    /// Geschwindigkeiten unter der Neutralstellung
    /// ausgegeben.
    Braking { since_ms: u64 },

    /// Neutralstellung
    ///
    /// Wird nach einer Bremsung ausgegeben, bevor
    /// der Zustand Rückwärtsfahrt aktiviert wird.
    BrakeNeutral { since_ms: u64 },

    /// Rückwärtsfahrt
    Reverse,
}

/// Hält den aktuellen Zustand des ESC-Signals.
pub(crate) struct StateMachine {
    state: State,
}


impl StateMachine {

    /// Zu Beginn wird die Neutralstellung ausgegeben,
    /// indem der Zustand `Arming` aufgerufen wird, um
    /// den ESC zu aktivieren.
    pub(crate) fn new(now_ms: u64) -> Self {
        Self {
            state: State::Arming { since_ms: now_ms },
        }
    }

    /// Liefert den aktuellen Zustand des ESC-Signals aus.
    pub(crate) fn state(&self) -> State {
        self.state
    }

    /// Aktualisiert den Zustandsautomat, ohne andere Systeme zu
    /// blockieren. Um auf blockierende Wartezeiten zu verzichten,
    /// wird diese Funktion regelmäßig aufgerufen. Sie vergleicht
    /// anschließend die übergebene Systemzeit mit der vergangenen
    /// Zustandsänderung und passt den Zustand entsprechend an.
    pub(crate) fn update(&mut self, target: Speed, now_ms: u64) -> u32 {

        // Entpackt den gewünschten Geschwindigkeitswert und speichert
        // diesen lokal zwischen.
        let permille = target.permille();

        // Gleichstrommotoren laufen erst ab einem gewissen Wert an,
        // davorverbrauchen sie nur unnötig Strom. Um diesen Zustand,
        // das sogenannte Deadband, zu verhindern, werden Werte um
        // die Neutralstellung herum als Neutralzustand gewertet.
        // Sie können in der `config.rs` definiert werden.
        let wants_forward = permille > DEADBAND_PERMILLE;
        let wants_reverse = permille < -DEADBAND_PERMILLE;

        // Erstellt eine lokale Kopie des aktuellen Zustands.
        let current = self.state;

        // Wertet den aktuellen Zustand aus und weist den
        // ermittelten Folgezustand `self.state` zu.
        //
        // RUST:  Durch den Rust-Ausdruck `match` garantiert
        // der rustc zur Compile-Zeit, dass alle Zustände
        // abgedeckt werden, um unerwartetem Fehlverhalten
        // vorzubeugen. Dabei wird immer der am ersten
        // passende Arm (in diesem Fall der Zustand `State`)
        // ausgeführt und alles weitere ignoriert.
        self.state = match current {

            // Initialisierung
            State::Arming { since_ms } => {

                if now_ms.saturating_sub(since_ms) >= ARMING_MS {

                    // Initialisierung vorbei, ab sofort
                    // können Befehle entgegengenommen
                    // werden.
                    State::Neutral

                } else {

                    current
                }
            }

            // Neutralstellung
            State::Neutral => {

                if wants_forward {

                    // Vorwärtsfahrt.
                    State::Forward

                } else if wants_reverse {

                    // Rückwärtsfahrt.
                    // Zunächst wird die Bremsphase
                    // aktiviert.
                    State::Braking { since_ms: now_ms }

                } else {
                    
                    current
                }
            }

            // Neutralstellung nach Bremsung
            State::BrakeNeutral { since_ms } => {

                // Berechnet, wie lange sich der ESC
                // in der Neutralstellung seit der Bremsung
                // befindet.
                let elapsed = now_ms.saturating_sub(since_ms);

                if wants_forward {

                    // Die Neutral-Pause wird abgebrochen,
                    // wenn das Auto vorwärts fahren soll.
                    State::Forward

                } else if elapsed >= BRAKE_NEUTRAL_TIMEOUT_MS {

                    // Nach einer bestimmten Zeit verfällt das
                    // Zeitfenster für den ESC und ein erneuter
                    // Impuls unter der Neutralstellung würde
                    // eine Bremsung auslösen. Um solche
                    // Synchronisationsfehler zu vermeiden,
                    // wird nach Ablauf dieses Timeouts die
                    // Neutralstellung erneut aktiviert.
                    State::Neutral

                } else if wants_reverse && elapsed >= NEUTRAL_HOLD_MS {

                    // Die Neutral-Pause ist abgelaufen und das Auto
                    // soll weiterhin rückwärts fahren, Zustand wird
                    // auf Rückwärtsfahrt gesetzt.
                    State::Reverse

                } else {

                    current
                }
            }

            // Vorwärtsfahrt
            State::Forward => {

                if wants_forward {

                    current

                } else if wants_reverse {
                    
                    // Aktiviert bei gewünschter
                    // Rückwärtsfahrt zunächst die
                    // Bremse.
                    State::Braking { since_ms: now_ms }

                } else {
                    
                    // Liegt kein weiterer Aufruf vor,
                    // wird der ESC zurück in Neutralstellung
                    // versetzt, um unkontrollierte Fahrten zu
                    // vermeiden.
                    State::Neutral
                }
            }

            // Bremsphase
            State::Braking { since_ms } => {

                if wants_forward {
                    
                    // Vorwärtsfahrt.
                    State::Forward

                } else if now_ms.saturating_sub(since_ms) >= BRAKE_HOLD_MS {
                    
                    // Neutral-Pause nach Bremsung, insbesondere
                    // vor Aktivierung der Rückwärtsfahrt.
                    State::BrakeNeutral { since_ms: now_ms }

                } else {

                    current
                }
            }

            // Rückwärtsfahrt
            State::Reverse => {

                if wants_reverse {

                    current

                } else if wants_forward {
                    
                    // Vorwärtsfahrt.
                    State::Forward

                } else {

                    // Liegt kein weiterer Aufruf vor,
                    // wird der ESC zurück in Neutralstellung
                    // versetzt, um unkontrollierte Fahrten zu vermeiden.
                    State::Neutral
                }
            }
        };

        // Die Pulsbreite wird für den
        // neuen Zustand abgerufen.
        self.pulse_us(target)
    }


    // Berechnet anhand des neuen Zustands
    // und der Soll-Geschwindigkeit die neue
    // PWM-Pulsbreite in Mikrosekunden.
    fn pulse_us(&self, target: Speed) -> u32 {

        match self.state {

            State::Arming { .. } | State::Neutral | State::BrakeNeutral { .. } => NEUTRAL_US,

            State::Braking { .. } => BRAKE_US,

            State::Forward => scale(target.permille(), FORWARD_MIN_US, FORWARD_MAX_US),
            State::Reverse => scale(-target.permille(), REVERSE_MIN_US, REVERSE_MAX_US),
        }
    }
}

// Bildet den Betrag der Soll-Geschwindigkeit (welche auf einer
// Promille-Skalar abstrahiert ist) linear auf den nutzbaren
// Pulsbreitenbereich ab.
fn scale(magnitude: i16, min_us: u32, max_us: u32) -> u32 {
    let usable = (Speed::MAX - DEADBAND_PERMILLE) as i32;

    let relative =  (magnitude.clamp(0, Speed::MAX) - DEADBAND_PERMILLE).max(0) as i32;

    let span = max_us as i32 - min_us as i32;

    (min_us as i32 + span * relative / usable) as u32
}
