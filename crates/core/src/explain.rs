//! The numbers the explainer clips draw (P12). A clip in clips.json may carry
//! a `figure`: the inputs of a worked example from a library source, in whole
//! cents, basis points (hundredths of a percent) and whole years. This module
//! turns it into the values the picture plots and the labels it writes, so
//! every number in a clip comes from here, as every number on the page does.
//! `examples/figures.rs` writes them out for `tools/manim/clips.py`, and
//! `tests/app.rs` checks the scene files against them.

use std::collections::BTreeMap;

use crate::api::fill;
use crate::data::{Clip, Figure};
use crate::intake::dollars;

/// One basis point is a hundredth of a percent; this many make the whole.
pub const WHOLE_BP: u64 = 10_000;

/// What a clip draws: each series of values in cents, and its labels with
/// their numbers filled in.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Drawing {
    pub id: String,
    pub cite: String,
    pub values: Vec<Vec<u64>>,
    pub texts: BTreeMap<String, String>,
}

/// a * n / d to the nearest whole, halves up.
fn scale(a: u64, n: u64, d: u64) -> u64 {
    let wide = u128::from(a) * u128::from(n) + u128::from(d / 2);
    u64::try_from(wide / u128::from(d)).unwrap_or(u64::MAX)
}

/// A start growing at `growth_bp` a year with `fee_bp` taken each year after
/// the growth, to the nearest cent each year: the value at the start of each
/// year, `years + 1` of them. The SEC's fee example works this way
/// (`sources/inv-fees.txt`).
pub fn grow(start_cents: u64, growth_bp: u64, fee_bp: u64, years: u32) -> Vec<u64> {
    let mut v = start_cents;
    let mut out = vec![v];
    for _ in 0..years {
        v = scale(v, WHOLE_BP + growth_bp, WHOLE_BP);
        v = scale(v, WHOLE_BP.saturating_sub(fee_bp), WHOLE_BP);
        out.push(v);
    }
    out
}

/// Interest on the start alone, never on earlier interest.
pub fn simple(start_cents: u64, growth_bp: u64, years: u32) -> Vec<u64> {
    (0..=years)
        .map(|y| start_cents + scale(start_cents, growth_bp * u64::from(y), WHOLE_BP))
        .collect()
}

/// A whole cut into parts by percent; the last part takes what rounding
/// leaves, so the parts always add up to the whole.
pub fn split(total_cents: u64, parts_pct: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = parts_pct.iter().map(|p| scale(total_cents, *p, 100)).collect();
    let given: u64 = out.iter().sum();
    if let Some(last) = out.last_mut() {
        *last = (*last + total_cents).saturating_sub(given);
    }
    out
}

/// Basis points as a percent for a reader: 400 -> "4%", 25 -> "0.25%".
pub fn percent(bp: u64) -> String {
    let whole = bp / 100;
    let part = bp % 100;
    if part == 0 {
        format!("{whole}%")
    } else if part.is_multiple_of(10) {
        format!("{whole}.{}%", part / 10)
    } else {
        format!("{whole}.{part:02}%")
    }
}

/// Cents to the nearest thousand dollars, as the SEC rounds its example.
pub fn about_thousands(cents: u64) -> String {
    dollars(scale(cents, 1, 100_000) * 100_000)
}

fn label(clip: &Clip, key: &str, values: &[(&str, String)]) -> String {
    clip.labels.get(key).map(|t| fill(t, values)).unwrap_or_default()
}

/// The clip's drawing, if it has a figure. Labels with no figure numbers
/// (the index fund's, the search's) come through as they are.
pub fn draw(clip: &Clip) -> Drawing {
    let mut texts: BTreeMap<String, String> = clip.labels.clone();
    let mut values = Vec::new();
    let mut cite = String::new();
    if let Some(f) = &clip.figure {
        cite = f.cite.clone();
        let common = common_values(f);
        for (k, t) in clip.labels.iter() {
            texts.insert(k.clone(), fill(t, &common));
        }
        match f.kind.as_str() {
            "fees" => {
                for (i, fee) in f.fees_bp.iter().enumerate() {
                    let series = grow(f.start_cents, f.growth_bp, *fee, f.years);
                    let end = series.last().copied().unwrap_or(0);
                    texts.insert(format!("fee_{i}"), label(clip, "fee", &[("fee", percent(*fee))]));
                    texts.insert(
                        format!("end_{i}"),
                        label(clip, "end", &[("amount", about_thousands(end))]),
                    );
                    values.push(series);
                }
                // the two are templates, filled once a fee above
                texts.remove("fee");
                texts.remove("end");
            }
            "compound" => {
                let both = grow(f.start_cents, f.growth_bp, 0, f.years);
                let plain = simple(f.start_cents, f.growth_bp, f.years);
                let (b, p) = (
                    both.last().copied().unwrap_or(0),
                    plain.last().copied().unwrap_or(0),
                );
                let whole = |c: u64| dollars(scale(c, 1, 100) * 100);
                texts.insert(
                    "end_both".into(),
                    label(clip, "end_both", &[("amount", whole(b))]),
                );
                texts.insert(
                    "end_plain".into(),
                    label(clip, "end_plain", &[("amount", whole(p))]),
                );
                texts.insert(
                    "extra".into(),
                    label(clip, "extra", &[("amount", whole(b.saturating_sub(p)))]),
                );
                values.push(both);
                values.push(plain);
            }
            "split" => {
                let parts = split(f.start_cents, &f.parts_pct);
                for (i, (cents, pct)) in parts.iter().zip(&f.parts_pct).enumerate() {
                    let key = format!("part_{i}");
                    texts.insert(
                        key.clone(),
                        label(
                            clip,
                            &key,
                            &[("pct", format!("{pct}%")), ("amount", dollars(*cents))],
                        ),
                    );
                }
                values.push(parts);
            }
            _ => {}
        }
    }
    Drawing {
        id: clip.id.clone(),
        cite,
        values,
        texts,
    }
}

fn common_values(f: &Figure) -> Vec<(&'static str, String)> {
    vec![
        ("amount", dollars(f.start_cents)),
        ("rate", percent(f.growth_bp)),
        ("years", f.years.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_secs_fee_example_comes_out_as_it_says() {
        // sources/inv-fees.txt: $100,000 growing 4% a year for 20 years is
        // worth about $208,000 with a 0.25% fee, $198,000 with 0.50% and
        // $179,000 with 1.00%.
        let ends: Vec<String> = [25, 50, 100]
            .iter()
            .map(|f| about_thousands(*grow(10_000_000, 400, *f, 20).last().unwrap()))
            .collect();
        assert_eq!(ends, ["$208,000", "$198,000", "$179,000"]);
    }

    #[test]
    fn compound_and_simple_by_hand() {
        assert_eq!(grow(100_000, 400, 0, 2), [100_000, 104_000, 108_160]);
        assert_eq!(simple(100_000, 400, 2), [100_000, 104_000, 108_000]);
    }

    #[test]
    fn a_split_adds_up_to_its_whole() {
        assert_eq!(split(100_000, &[50, 30, 20]), [50_000, 30_000, 20_000]);
        assert_eq!(split(100, &[33, 33, 34]), [33, 33, 34]);
        assert_eq!(split(1, &[50, 50]).iter().sum::<u64>(), 1);
    }

    #[test]
    fn percents_are_written_as_a_reader_writes_them() {
        assert_eq!(percent(400), "4%");
        assert_eq!(percent(25), "0.25%");
        assert_eq!(percent(50), "0.5%");
        assert_eq!(percent(100), "1%");
    }
}
