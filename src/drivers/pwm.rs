//! Zentrales Modul für die PWM-Taktgebung der RC-Aktoren.
//!
//! Dieses Modul kapselt die hardwarenahe PWM-Konfiguration und
//! rechnet Pulsbreiten in Mikrosekunden proportional in die
//! 14-bit-Auflösung des ESP32-LEDC-Timers um.

/// Legt eine Frequenz von 50 Hz in Mikrosekunden als
/// Standard-Taktung des Electronic Speed Controller (ESC)
/// und des Lenkservos fest.
const PERIOD_US: u32 = 20_000;

/// Die Auflösung des Hardware-Timers wird auf 14 Bit
/// festgelegt, um eine gleichmäßige Beschleunigung
/// zu ermöglichen.
const MAX_DUTY: u32 = 1 << 14;

/// Untere Grenze für gültige Pulsbreiten in Mikrosekunden,
/// um ungültige Steuersignale an die Hardware zu verhindern.
const MIN_US: u32 = 1_000;

/// Obere Grenze für gültige Pulsbreiten in Mikrosekunden,
/// um ungültige Steuersignale an die Hardware zu verhindern.
const MAX_US: u32 = 2_000;

/// Rechnet eine Pulsbreite in Mikrosekunden in den passenden
/// PWM-Duty-Cycle um.
pub(crate) fn us_to_duty(us: u32) -> u32 {

    // Sollte die angegebene Pulsbreite den festgelegten
    // Minimal- oder Maximalwert unter- oder überschreiten,
    // wird diese auf die jeweilige Grenze begrenzt und
    // erhält dabei den entsprechenden Wert (also
    // die Minimal- oder die Maximalgrenze).
    let clamped = us.clamp(MIN_US, MAX_US);

    // Rechnet die angegebene Pulsbreite proportional
    // in die Auflösung des PWM-Timers um.
    (MAX_DUTY * clamped ) / PERIOD_US 
}
