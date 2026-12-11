//! The *Query wizard* of `prometheus` alarms (`components::promql_wizard`): what the user picks
//! (a Ceilometer metric, the instances or the whole project, how several are combined and the
//! rate window) and the PromQL it stands for. [`PromWizard::parse`] reads back only the shapes
//! [`PromWizard::to_query`] writes; any other query stays a raw one.

use serde::{Deserialize, Serialize};

/// A metric the wizard offers: Ceilometer's names in Prometheus, as the (i) of the *Query* field
/// lists them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PromMetric {
    #[default]
    Cpu,
    Memory,
    DiskRead,
    DiskWrite,
    NetIn,
    NetOut,
}

impl PromMetric {
    /// Every metric, in the order the wizard shows them.
    pub const ALL: [PromMetric; 6] = [
        PromMetric::Cpu,
        PromMetric::Memory,
        PromMetric::DiskRead,
        PromMetric::DiskWrite,
        PromMetric::NetIn,
        PromMetric::NetOut,
    ];

    /// The metric's name in Prometheus.
    pub fn name(self) -> &'static str {
        match self {
            PromMetric::Cpu => "ceilometer_cpu",
            PromMetric::Memory => "ceilometer_memory_usage",
            PromMetric::DiskRead => "ceilometer_disk_device_read_bytes",
            PromMetric::DiskWrite => "ceilometer_disk_device_write_bytes",
            PromMetric::NetIn => "ceilometer_network_incoming_bytes",
            PromMetric::NetOut => "ceilometer_network_outgoing_bytes",
        }
    }

    /// A counter (a running total, read through `rate()`) rather than a value.
    pub fn counter(self) -> bool {
        self != PromMetric::Memory
    }

    /// What turns the value into the shown unit: CPU time is in nanoseconds per second, so
    /// dividing by 10⁷ gives the % of one vCPU.
    fn scale(self) -> &'static str {
        match self {
            PromMetric::Cpu => " / 10000000",
            _ => "",
        }
    }

    /// The unit of the value, as the *Threshold* box shows it.
    pub fn unit(self) -> &'static str {
        match self {
            PromMetric::Cpu => "%",
            PromMetric::Memory => "MB",
            _ => "B/s",
        }
    }
}

/// How the values of several instances become one number (PromQL's aggregation operators).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PromCombine {
    #[default]
    Avg,
    Max,
    Min,
    Sum,
}

impl PromCombine {
    pub const ALL: [PromCombine; 4] = [PromCombine::Avg, PromCombine::Max, PromCombine::Min, PromCombine::Sum];

    pub fn op(self) -> &'static str {
        match self {
            PromCombine::Avg => "avg",
            PromCombine::Max => "max",
            PromCombine::Min => "min",
            PromCombine::Sum => "sum",
        }
    }
}

/// The rate windows offered, in minutes.
pub const PROM_WINDOWS: [u32; 4] = [1, 5, 10, 15];

/// What the alarm watches: some instances by ID, or every instance of a project.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PromScope {
    Instances(Vec<String>),
    Project(String),
}

impl Default for PromScope {
    fn default() -> Self {
        PromScope::Instances(Vec::new())
    }
}

/// The wizard's choices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromWizard {
    pub metric: PromMetric,
    pub scope: PromScope,
    /// Used when there is more than one value: several instances or a project.
    pub combine: PromCombine,
    /// The `rate()` window of counters, in minutes.
    pub window_min: u32,
}

impl Default for PromWizard {
    fn default() -> Self {
        PromWizard {
            metric: PromMetric::Cpu,
            scope: PromScope::default(),
            combine: PromCombine::Avg,
            window_min: 5,
        }
    }
}

/// A label value inside PromQL's double quotes.
fn quote(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A literal inside a `=~` regex (then quoted by [`quote`]).
fn regex_literal(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            let special = "\\.+*?()|[]{}^$".contains(c);
            special.then_some('\\').into_iter().chain([c])
        })
        .collect()
}

/// IDs the parser accepts: what Nova and Keystone hand out (UUIDs, with or without dashes).
fn plain_id(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

impl PromWizard {
    /// More than one value to combine.
    pub fn combines(&self) -> bool {
        match &self.scope {
            PromScope::Project(_) => true,
            PromScope::Instances(ids) => ids.len() > 1,
        }
    }

    /// The PromQL; `None` until there is something to watch (no instance, no project).
    pub fn to_query(&self) -> Option<String> {
        let selector = match &self.scope {
            PromScope::Project(p) if !p.is_empty() => format!("project=\"{}\"", quote(p)),
            PromScope::Instances(ids) if ids.len() == 1 => format!("resource=\"{}\"", quote(&ids[0])),
            PromScope::Instances(ids) if ids.len() > 1 => {
                let alt: Vec<String> = ids.iter().map(|i| regex_literal(i)).collect();
                format!("resource=~\"{}\"", quote(&alt.join("|")))
            }
            _ => return None,
        };
        let m = self.metric;
        let mut q = format!("{}{{{selector}}}", m.name());
        if m.counter() {
            q = format!("rate({q}[{}m])", self.window_min);
        }
        if self.combines() {
            q = format!("{}({q})", self.combine.op());
        }
        Some(q + m.scale())
    }

    /// The choices behind a query [`to_query`](Self::to_query) wrote; `None` for anything else.
    pub fn parse(query: &str) -> Option<PromWizard> {
        let mut s = query.trim();
        let scaled = s.strip_suffix(" / 10000000");
        if let Some(rest) = scaled {
            s = rest;
        }
        let mut combine = None;
        for c in PromCombine::ALL {
            if let Some(inner) = s
                .strip_prefix(c.op())
                .and_then(|r| r.strip_prefix('('))
                .and_then(|r| r.strip_suffix(')'))
            {
                combine = Some(c);
                s = inner;
                break;
            }
        }
        let mut window = None;
        if let Some(inner) = s.strip_prefix("rate(").and_then(|r| r.strip_suffix("m])")) {
            let (sel, w) = inner.rsplit_once('[')?;
            window = Some(w.parse::<u32>().ok().filter(|w| PROM_WINDOWS.contains(w))?);
            s = sel;
        }
        let (name, rest) = s.split_once('{')?;
        let body = rest.strip_suffix('}')?;
        let metric = PromMetric::ALL.into_iter().find(|m| m.name() == name)?;
        if metric.counter() != window.is_some() || (metric.scale().is_empty() == scaled.is_some()) {
            return None;
        }
        let (label, value) = body.split_once('=')?;
        let (regex, value) = match value.strip_prefix('~') {
            Some(v) => (true, v),
            None => (false, value),
        };
        let value = value.strip_prefix('"')?.strip_suffix('"')?;
        let scope = match (label, regex) {
            ("project", false) if plain_id(value) => PromScope::Project(value.to_string()),
            ("resource", false) if plain_id(value) => PromScope::Instances(vec![value.to_string()]),
            ("resource", true) => {
                let ids: Vec<String> = value.split('|').map(str::to_string).collect();
                let mut unique = ids.clone();
                unique.sort();
                unique.dedup();
                if ids.len() < 2 || unique.len() != ids.len() || !ids.iter().all(|i| plain_id(i)) {
                    return None;
                }
                PromScope::Instances(ids)
            }
            _ => return None,
        };
        let w = PromWizard {
            metric,
            scope,
            combine: combine.unwrap_or_default(),
            window_min: window.unwrap_or(5),
        };
        (w.combines() == combine.is_some()).then_some(w)
    }

    /// The unit of the value a query gives, when the wizard can read it (for the *Threshold* box).
    pub fn unit_of(query: &str) -> Option<&'static str> {
        Self::parse(query).map(|w| w.metric.unit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "e67689be-b0cf-4689-a7b7-f607af58b858";
    const B: &str = "1b4c9d02-55e1-4a3f-9c6e-0d2f7a8b9c10";
    const P: &str = "3f2a9c1e7b6d4e0f8a1b2c3d4e5f6a7b";

    fn w(metric: PromMetric, scope: PromScope) -> PromWizard {
        PromWizard {
            metric,
            scope,
            ..Default::default()
        }
    }

    #[test]
    fn queries_for_one_several_and_the_project() {
        let one = PromScope::Instances(vec![A.into()]);
        let two = PromScope::Instances(vec![A.into(), B.into()]);
        let all = PromScope::Project(P.into());
        assert_eq!(
            w(PromMetric::Cpu, one.clone()).to_query().unwrap(),
            format!("rate(ceilometer_cpu{{resource=\"{A}\"}}[5m]) / 10000000")
        );
        assert_eq!(
            w(PromMetric::Memory, one).to_query().unwrap(),
            format!("ceilometer_memory_usage{{resource=\"{A}\"}}")
        );
        assert_eq!(
            w(PromMetric::Cpu, two.clone()).to_query().unwrap(),
            format!("avg(rate(ceilometer_cpu{{resource=~\"{A}|{B}\"}}[5m])) / 10000000")
        );
        let mut max = w(PromMetric::Memory, two);
        max.combine = PromCombine::Max;
        assert_eq!(
            max.to_query().unwrap(),
            format!("max(ceilometer_memory_usage{{resource=~\"{A}|{B}\"}})")
        );
        let mut net = w(PromMetric::NetIn, all);
        net.combine = PromCombine::Sum;
        net.window_min = 15;
        assert_eq!(
            net.to_query().unwrap(),
            format!("sum(rate(ceilometer_network_incoming_bytes{{project=\"{P}\"}}[15m]))")
        );
        assert_eq!(w(PromMetric::Cpu, PromScope::Instances(vec![])).to_query(), None);
        assert_eq!(w(PromMetric::Cpu, PromScope::Project(String::new())).to_query(), None);
    }

    #[test]
    fn every_metric_and_scope_reads_back() {
        let scopes = [
            PromScope::Instances(vec![A.into()]),
            PromScope::Instances(vec![A.into(), B.into()]),
            PromScope::Project(P.into()),
        ];
        for metric in PromMetric::ALL {
            for scope in &scopes {
                for combine in PromCombine::ALL {
                    for window_min in PROM_WINDOWS {
                        let mut x = PromWizard {
                            metric,
                            scope: scope.clone(),
                            combine,
                            window_min,
                        };
                        // What the query can't carry comes back as the defaults.
                        if !x.combines() {
                            x.combine = PromCombine::Avg;
                        }
                        if !metric.counter() {
                            x.window_min = 5;
                        }
                        let q = x.to_query().unwrap();
                        assert_eq!(PromWizard::parse(&q), Some(x), "{q}");
                    }
                }
            }
        }
    }

    #[test]
    fn hand_written_queries_stay_raw() {
        for q in [
            "",
            "up",
            "ceilometer_cpu",
            // A counter without rate(), a gauge with it.
            &format!("ceilometer_cpu{{resource=\"{A}\"}} / 10000000"),
            &format!("rate(ceilometer_memory_usage{{resource=\"{A}\"}}[5m])"),
            // CPU without its scale, another scale, another window, another function.
            &format!("rate(ceilometer_cpu{{resource=\"{A}\"}}[5m])"),
            &format!("rate(ceilometer_cpu{{resource=\"{A}\"}}[5m]) / 1000"),
            &format!("rate(ceilometer_cpu{{resource=\"{A}\"}}[7m]) / 10000000"),
            &format!("max_over_time(ceilometer_memory_usage{{resource=\"{A}\"}}[30m])"),
            // An aggregation over one instance, none over several, a repeated ID.
            &format!("avg(ceilometer_memory_usage{{resource=\"{A}\"}})"),
            &format!("ceilometer_memory_usage{{resource=~\"{A}|{B}\"}}"),
            &format!("avg(ceilometer_memory_usage{{resource=~\"{A}|{A}\"}})"),
            // Other labels, more than one, a real regex.
            &format!("ceilometer_memory_usage{{instance=\"{A}\"}}"),
            &format!("ceilometer_memory_usage{{resource=\"{A}\",project=\"{P}\"}}"),
            "avg(ceilometer_memory_usage{resource=~\"web-.*|db\"})",
            "ceilometer_unknown{resource=\"x\"}",
        ] {
            assert_eq!(PromWizard::parse(q), None, "{q}");
        }
    }

    #[test]
    fn odd_ids_are_escaped_and_not_read_back() {
        let x = w(
            PromMetric::Memory,
            PromScope::Instances(vec!["a\"b".into(), "c.d|e".into()]),
        );
        let q = x.to_query().unwrap();
        assert_eq!(q, r#"avg(ceilometer_memory_usage{resource=~"a\"b|c\\.d\\|e"})"#);
        assert_eq!(PromWizard::parse(&q), None);
    }

    #[test]
    fn the_unit_follows_the_metric() {
        let q = |m| w(m, PromScope::Instances(vec![A.into()])).to_query().unwrap();
        assert_eq!(PromWizard::unit_of(&q(PromMetric::Cpu)), Some("%"));
        assert_eq!(PromWizard::unit_of(&q(PromMetric::Memory)), Some("MB"));
        assert_eq!(PromWizard::unit_of(&q(PromMetric::DiskWrite)), Some("B/s"));
        assert_eq!(PromWizard::unit_of("up"), None);
    }
}
