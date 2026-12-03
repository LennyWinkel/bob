//! Über dieses Modul wird der ESC angesteuert.
//!
//! Die Grundidee ist dabei, dass die
//! spätere logische Software-Steuerung nicht
//! mit genauen Pulsbreiten, sondern ausschließlich
//! mit abstrahierten Geschwindigkeits-Werten
//! auf einer Skala arbeitet. Diese werden
//! in diesem Modul übersetzt und als
//! PWM-Signale an den ESC ausgegeben.
//!
//! Aufbau des Moduls:
//!
//! * 'speed': Definition der abstrahierten Geschwindigkeitsskala.
//! * 'config': Kalibrierung und sonstige Definitionen.
//! * 'state': Zustandsautomat für die einzelnen Pulsbreiten.
//! * 'driver': Verbindet die Submodule; arbeitet direkt mit der Hardware.

mod config;
mod driver;
mod speed;
mod state;

pub use driver::Esc;
pub use speed::Speed;
pub use state::State as EscState;
