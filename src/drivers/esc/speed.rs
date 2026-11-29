//! Abstrahierte Geschwindigkeitssteuerung
//!
//! Die spätere logische Steuerung auf Software-Ebene
//! kennt weder die Pulsbreiten noch die PWM-Werte.
//! Stattdessen gibt sie eine Geschwindigkeit auf einer
//! Promille-Skalar vor:
//!
//! * +1000 entspricht der maximal erlaubten Vorwärtsgeschwindigkeit,
//! * 0     entspricht der Neutralstellung,
//! * -1000 entspricht der maximal erlaubten Rückwärtsgeschwindigkeit.
//!
//! Die Grenzen der Geschwindigkeit, die bei der Umwandlung
//! berücksichtigt werden, sind in config.rs definiert.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]

/// Erstellt einen neuen Datentypen, über
/// den später die Soll-Geschwindigkeit
/// angegeben wird.
pub struct Speed(i16);

impl Speed {
    
    /// Obergrenze der abstrahierten Skala
    pub const MAX: i16 = 1_000;

    /// Vordefinierter Stillstand
    pub const ZERO: Speed = Speed(0);

    /// Nimmt die Geschwindigkeitswerte aus der
    /// Software-Steuerung entgegen und grenzt
    /// sie auf die erlaubten Min/Max-Werte ein.
    pub const fn from_permille(permille: i16) -> Self {

        let limited = if permille > Self::MAX {

            // Permille ist größer als der zugelassene
            // Maximalwert, daher wird die Geschwindigkeit
            // auf den Maximalwert gesetzt.
            Self::MAX

        } else if permille < -Self::MAX {

            // Permille ist kleiner als der zugelassene
            // Minimalwert, daher wird die Geschwindigkeit
            // auf den Minimalwert gesetzt.
            -Self::MAX

        } else {

            // Permille ist erlaubt, wird als
            // Geschwindigkeit übergeben.
            permille

        };
        
        // Eine Speed-Instanz wird erstellt und
        // mit dem zuvor limitierten Wert gefüllt.
        Speed(limited)
    }

    /// Gibt den Geschwindigkeitswert in Promille
    /// zurück. Dies geschieht zentral an dieser
    /// Stelle, damit die Sicherheitsgrenzen
    /// nicht von anderen Stellen im Code
    /// geändert werden können.
    pub const fn permille(self) -> i16 {
        self.0
    }
}
