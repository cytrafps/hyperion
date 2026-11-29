//! Types de valeurs lus dans la config : tailles en octets et listes de cœurs.

use std::fmt;
use std::str::FromStr;

use serde::Deserialize;

/// Taille en octets, écrite en multiples binaires : `512M`, `16G`, `1T`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct Bytes(pub u64);

pub const KIB: u64 = 1 << 10;
pub const MIB: u64 = 1 << 20;
pub const GIB: u64 = 1 << 30;
pub const TIB: u64 = 1 << 40;

impl FromStr for Bytes {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let split = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let (num, unit) = s.split_at(split);
        let n: u64 = num
            .parse()
            .map_err(|_| format!("taille invalide : « {s} »"))?;
        let mult = match unit {
            "K" => KIB,
            "M" => MIB,
            "G" => GIB,
            "T" => TIB,
            _ => {
                return Err(format!(
                    "unité inconnue dans « {s} » : utiliser K, M, G ou T"
                ));
            }
        };
        n.checked_mul(mult)
            .filter(|&b| b > 0)
            .map(Bytes)
            .ok_or_else(|| format!("taille hors limites : « {s} »"))
    }
}

impl TryFrom<String> for Bytes {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl fmt::Display for Bytes {
    /// Plus grande unité qui tombe juste : `16G`, `1536M`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (mult, unit) in [(TIB, 'T'), (GIB, 'G'), (MIB, 'M'), (KIB, 'K')] {
            if self.0.is_multiple_of(mult) {
                return write!(f, "{}{unit}", self.0 / mult);
            }
        }
        write!(f, "{}", self.0)
    }
}

/// Liste de cœurs physiques : `8-11`, `2,4,6`, `0-3,8`. Triée, sans doublon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct CpuList(Vec<u32>);

impl CpuList {
    #[must_use]
    pub fn cores(&self) -> &[u32] {
        &self.0
    }
}

impl FromStr for CpuList {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || format!("liste de cœurs invalide : « {s} »");
        let mut cores = Vec::new();
        for part in s.split(',').map(str::trim) {
            match part.split_once('-') {
                Some((a, b)) => {
                    let (a, b): (u32, u32) =
                        (a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?);
                    if a > b {
                        return Err(bad());
                    }
                    cores.extend(a..=b);
                }
                None => cores.push(part.parse().map_err(|_| bad())?),
            }
        }
        cores.sort_unstable();
        cores.dedup();
        Ok(Self(cores))
    }
}

impl TryFrom<String> for CpuList {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl fmt::Display for CpuList {
    /// Forme compacte : `8-11,14`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        let mut i = 0;
        while i < self.0.len() {
            let start = self.0[i];
            let mut end = start;
            while i + 1 < self.0.len() && self.0[i + 1] == end + 1 {
                i += 1;
                end = self.0[i];
            }
            if !first {
                f.write_str(",")?;
            }
            first = false;
            if start == end {
                write!(f, "{start}")?;
            } else {
                write!(f, "{start}-{end}")?;
            }
            i += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tailles() {
        assert_eq!("16G".parse::<Bytes>().unwrap(), Bytes(16 * GIB));
        assert_eq!("512M".parse::<Bytes>().unwrap().to_string(), "512M");
        assert_eq!(Bytes(1536 * MIB).to_string(), "1536M");
        assert!("16".parse::<Bytes>().is_err());
        assert!("16Go".parse::<Bytes>().is_err());
        assert!("0G".parse::<Bytes>().is_err());
    }

    #[test]
    fn listes_de_coeurs() {
        let l: CpuList = "14, 8-11,9".parse().unwrap();
        assert_eq!(l.cores(), &[8, 9, 10, 11, 14]);
        assert_eq!(l.to_string(), "8-11,14");
        assert!("11-8".parse::<CpuList>().is_err());
        assert!("a-b".parse::<CpuList>().is_err());
    }
}
