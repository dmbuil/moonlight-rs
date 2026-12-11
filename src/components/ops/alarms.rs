//! Alarming (Aodh).

use super::*;
use crate::components::controls::RadioStyle;
use crate::components::dialog::{FieldWidth, Look};
use crate::i18n::alarm_recreate_warning;

/// The unit of a `prometheus` alarm's threshold, when the *Query wizard* can read its query.
fn threshold_unit(v: &Vals) -> Option<&'static str> {
    let prometheus = v.get("type").is_none_or(|t| t == "prometheus");
    prometheus
        .then(|| v.get("promql").and_then(|q| PromWizard::unit_of(q)))
        .flatten()
}

/// The selected alarm type, while creating.
fn alarm_type(v: &Vals) -> &str {
    v.get("type").map(String::as_str).unwrap_or("")
}

/// Types with a threshold and a comparison (`prometheus` and the Gnocchi ones; `event` and
/// `composite` have none).
fn alarm_compares(v: &Vals) -> bool {
    let t = alarm_type(v);
    t == "prometheus" || t.starts_with("gnocchi_")
}

/// Gnocchi types: they take an aggregation method, a granularity and evaluation periods.
fn alarm_gnocchi(v: &Vals) -> bool {
    alarm_type(v).starts_with("gnocchi_")
}

/// Types with one metric name and a resource type.
fn alarm_metric(v: &Vals) -> bool {
    matches!(
        alarm_type(v),
        "gnocchi_resources_threshold" | "gnocchi_aggregation_by_resources_threshold"
    )
}

/// The fields' types: `(field, types it belongs to, visibility while creating)`.
type AlarmFieldTypes = (&'static [&'static str], fn(&Vals) -> bool);

/// The threshold and comparison fields: see `alarm_compares`.
const COMPARES: AlarmFieldTypes = (
    &[
        "prometheus",
        "gnocchi_resources_threshold",
        "gnocchi_aggregation_by_metrics_threshold",
        "gnocchi_aggregation_by_resources_threshold",
    ],
    alarm_compares,
);

/// The aggregation, granularity and evaluation period fields: see `alarm_gnocchi`.
const GNOCCHI: AlarmFieldTypes = (
    &[
        "gnocchi_resources_threshold",
        "gnocchi_aggregation_by_metrics_threshold",
        "gnocchi_aggregation_by_resources_threshold",
    ],
    alarm_gnocchi,
);

/// The metric and resource type fields: see `alarm_metric`.
const METRIC: AlarmFieldTypes = (
    &[
        "gnocchi_resources_threshold",
        "gnocchi_aggregation_by_resources_threshold",
    ],
    alarm_metric,
);

/// *Create Alarm* (`spec` = `None`) and *Edit Alarm*, a wizard: *Alarm* (enabled, name,
/// description, severity), *Condition* (the type as cards, then its fields; on edit the type is
/// fixed and only its fields show), *Actions* and *Schedule* (the time windows). Aodh's PUT
/// replaces the whole alarm, so an edit starts from the alarm's [`AlarmSpec`]. `types` are the
/// cards *Create Alarm* offers ([`Capabilities::alarm_types`]); a new alarm starts on the first.
/// With `recreate` (`[alarming] recreate_on_edit`) an edit creates a new alarm and deletes the old
/// one ([`OsAction::AlarmRecreate`]), and the first step warns about the new ID.
pub fn alarm_dialog(lang: Lang, edit: Option<(&str, &AlarmSpec)>, types: &[&str], recreate: bool) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    let base = edit.map(|(_, s)| s.clone()).unwrap_or_else(|| AlarmSpec {
        alarm_type: types.first().unwrap_or(&"prometheus").to_string(),
        severity: "low".into(),
        enabled: true,
        comparison: "gt".into(),
        resource_type: "instance".into(),
        aggregation: "mean".into(),
        granularity: Some(300),
        evaluation_periods: Some(1),
        event_type: "*".into(),
        ..Default::default()
    });
    let fixed = edit.map(|(_, s)| s.alarm_type.clone());
    // While creating, a field shows for its types; on edit, it is there only for the alarm's type.
    let of = |(types, show): AlarmFieldTypes, f: Field| -> Option<Field> {
        match &fixed {
            Some(ty) => types.contains(&ty.as_str()).then_some(f),
            None => Some(f.show_if(show)),
        }
    };
    let only = |ty: &'static str, f: Field| -> Option<Field> {
        match &fixed {
            Some(t) => (t == ty).then_some(f),
            None => Some(f.when("type", ty)),
        }
    };
    let num = |n: Option<i64>| n.map(|n| n.to_string()).unwrap_or_default();
    let type_keys = [
        ("prometheus", K::AlarmTypePrometheus, K::AlarmTypePrometheusNote),
        (
            "gnocchi_resources_threshold",
            K::AlarmTypeGnocchiResource,
            K::AlarmTypeGnocchiResourceNote,
        ),
        (
            "gnocchi_aggregation_by_metrics_threshold",
            K::AlarmTypeGnocchiMetrics,
            K::AlarmTypeGnocchiMetricsNote,
        ),
        (
            "gnocchi_aggregation_by_resources_threshold",
            K::AlarmTypeGnocchiResources,
            K::AlarmTypeGnocchiResourcesNote,
        ),
        ("event", K::AlarmTypeEvent, K::AlarmTypeEventNote),
    ];
    let type_keys: Vec<_> = type_keys.into_iter().filter(|(v, _, _)| types.contains(v)).collect();
    let notes = type_keys.iter().map(|(v, _, n)| (v.to_string(), tr(*n))).collect();
    let types = options(&type_keys.iter().map(|(v, k, _)| (*v, *k)).collect::<Vec<_>>(), lang);
    let comparisons = Source::Static(
        ALARM_COMPARISONS
            .iter()
            .map(|c| (c.to_string(), format!("{} ({c})", comparison_symbol(c))))
            .collect(),
    );
    // An aggregation Gnocchi defines but the list doesn't have stays selectable.
    let mut aggregations: Vec<&str> = ALARM_AGGREGATIONS.to_vec();
    if !base.aggregation.is_empty() && !aggregations.contains(&base.aggregation.as_str()) {
        aggregations.push(&base.aggregation);
    }
    let lines = |v: &[String]| v.join("\n");
    let severities = options(
        &[
            ("low", K::SeverityLow),
            ("moderate", K::SeverityModerate),
            ("critical", K::SeverityCritical),
        ],
        lang,
    );
    // The colours of the Alarms list's severity pills.
    let tones = vec![
        ("low".into(), "off"),
        ("moderate".into(), "warn"),
        ("critical".into(), "err"),
    ];
    let mut fields = vec![
        Field::check("enabled", tr(K::EnabledCol), base.enabled)
            .look(Look::Switch)
            .help(tr(K::AlarmEnabledHelp)),
        Field::text("name", tr(K::Name))
            .value(base.name.clone())
            .required()
            .floating()
            .width(FieldWidth::L)
            .help(tr(K::AlarmNameHelp)),
        Field::text("description", tr(K::Description))
            .value(base.description.clone())
            .floating()
            .width(FieldWidth::L)
            .help(tr(K::AlarmDescriptionHelp)),
        Field::select("severity", tr(K::Severity), severities)
            .value(base.severity.clone())
            .required()
            .look(Look::Radios(RadioStyle::Tones(tones)))
            .help(tr(K::SeverityHelp)),
    ];
    if fixed.is_none() {
        fields.push(
            Field::select("type", tr(K::Type), types)
                .value(base.alarm_type.clone())
                .required()
                .look(Look::Radios(RadioStyle::Cards(notes)))
                .help(tr(K::AlarmTypeHelp))
                .tip(tr(K::TipAlarmType)),
        );
    }
    // Long text keeps its title above the box, with the (i) beside the title; short fields are
    // floating boxes with the (i) beside them.
    fields.extend(
        [
            only(
                "prometheus",
                Field::promql("promql", tr(K::Query))
                    .value(base.query.clone())
                    .required()
                    .help(tr(K::PromqlHelp))
                    .tip(tr(K::TipPromql)),
            ),
            of(
                METRIC,
                Field::text("metric", tr(K::Metric))
                    .value(base.metric.clone())
                    .required()
                    .floating()
                    .half()
                    .help(tr(K::AlarmMetricHelp))
                    .tip(tr(K::TipMetric)),
            ),
            of(
                METRIC,
                Field::text("resource_type", tr(K::ResourceType))
                    .value(base.resource_type.clone())
                    .required()
                    .floating()
                    .half()
                    .help(tr(K::AlarmResourceTypeHelp))
                    .tip(tr(K::TipResourceType)),
            ),
            only(
                "gnocchi_resources_threshold",
                Field::text("resource_id", tr(K::ResourceId))
                    .value(base.resource_id.clone())
                    .required()
                    .floating()
                    .width(FieldWidth::L)
                    .help(tr(K::AlarmResourceIdHelp))
                    .tip(tr(K::TipResourceId)),
            ),
            only(
                "gnocchi_aggregation_by_metrics_threshold",
                Field::area("metrics", tr(K::MetricIds))
                    .value(lines(&base.metrics))
                    .required()
                    .help(tr(K::MetricIdsHelp))
                    .tip(tr(K::TipMetricIds)),
            ),
            only(
                "gnocchi_aggregation_by_resources_threshold",
                Field::area("search", tr(K::Query))
                    .value(base.query.clone())
                    .required()
                    .help(tr(K::GnocchiSearchHelp))
                    .tip(tr(K::TipGnocchiSearch)),
            ),
            only(
                "event",
                Field::text("event_type", tr(K::EventType))
                    .value(base.event_type.clone())
                    .floating()
                    .width(FieldWidth::L)
                    .help(tr(K::EventTypeHelp))
                    .tip(tr(K::TipEventType)),
            ),
            only(
                "event",
                Field::area("event_query", tr(K::Query))
                    .value(lines(&base.event_query))
                    .help(tr(K::EventQueryHelp))
                    .tip(tr(K::TipEventQuery)),
            ),
            of(
                GNOCCHI,
                Field::select("aggregation", tr(K::Aggregation), options_raw(&aggregations))
                    .value(base.aggregation.clone())
                    .required()
                    .floating()
                    .short()
                    .new_line()
                    .help(tr(K::AggregationHelp))
                    .tip(tr(K::TipAggregation)),
            ),
            of(
                COMPARES,
                Field::select("comparison", tr(K::Comparison), comparisons)
                    .value(base.comparison.clone())
                    .required()
                    .floating()
                    .short()
                    .help(tr(K::ComparisonHelp))
                    .tip(tr(K::TipComparison)),
            ),
            of(
                COMPARES,
                Field::text("threshold", tr(K::Threshold))
                    .value(base.threshold.map(|t| t.to_string()).unwrap_or_default())
                    .required()
                    .floating()
                    .short()
                    .unit_from(threshold_unit)
                    .help(tr(K::ThresholdHelp))
                    .tip(tr(K::TipThreshold)),
            ),
            of(
                GNOCCHI,
                Field::number("granularity", tr(K::Granularity), 1)
                    .value(num(base.granularity))
                    .required()
                    .floating()
                    .suffix("s")
                    .short()
                    .new_line()
                    .help(tr(K::GranularityHelp))
                    .tip(tr(K::TipGranularity)),
            ),
            of(
                GNOCCHI,
                Field::number("evaluation_periods", tr(K::EvaluationPeriods), 1)
                    .value(num(base.evaluation_periods))
                    .required()
                    .look(Look::Counter { max: 100 })
                    .short()
                    .help(tr(K::EvaluationPeriodsHelp))
                    .tip(tr(K::TipEvaluationPeriods)),
            ),
        ]
        .into_iter()
        .flatten(),
    );
    let windows: Vec<WindowRow> = base.time_constraints.iter().map(WindowRow::from_constraint).collect();
    fields.extend([
        Field::area("alarm_actions", tr(K::OnAlarm))
            .value(lines(&base.alarm_actions))
            .help(tr(K::AlarmActionsHelp))
            .tip(tr(K::TipAlarmActions)),
        Field::area("ok_actions", tr(K::OnOk))
            .value(lines(&base.ok_actions))
            .help(tr(K::OkActionsHelp)),
        Field::area("insufficient_data_actions", tr(K::OnInsufficientData))
            .value(lines(&base.insufficient_data_actions))
            .help(tr(K::InsufficientDataActionsHelp)),
        Field::check("repeat_actions", tr(K::RepeatActions), base.repeat_actions)
            .look(Look::Switch)
            .help(tr(K::RepeatActionsHelp)),
        Field::time_windows("windows", tr(K::TimeWindows), &windows).help(tr(K::TimeWindowsHelp)),
    ]);
    let condition: Vec<&'static str> = fields
        .iter()
        .map(|f| f.name)
        .filter(|n| {
            !matches!(*n, "enabled" | "name" | "description" | "severity")
                && !ACTION_FIELDS.contains(n)
                && *n != "windows"
        })
        .collect();
    let steps = vec![
        Step::new(tr(K::AlarmStepAlarm), &["enabled", "name", "description", "severity"])
            .help(tr(K::AlarmStepAlarmHelp))
            .required(),
        Step::new(tr(K::AlarmStepCondition), &condition)
            .help(tr(if fixed.is_some() {
                K::AlarmStepConditionFixed
            } else {
                K::AlarmStepConditionHelp
            }))
            .required(),
        Step::new(tr(K::AlarmStepActions), &ACTION_FIELDS).help(tr(K::AlarmStepActionsHelp)),
        Step::new(tr(K::AlarmStepSchedule), &["windows"]).help(tr(K::AlarmStepScheduleHelp)),
    ];
    let id = edit.map(|(id, _)| id.to_string());
    let title = tr(if id.is_some() { K::EditAlarm } else { K::CreateAlarm });
    let submit = if id.is_some() { tr(K::Save) } else { title.clone() };
    let warning = id
        .as_deref()
        .filter(|_| recreate)
        .map(|id| alarm_recreate_warning(lang, id));
    let mut d = Dialog::form(title, submit, fields, move |v| {
        let alarm_type = fixed.clone().unwrap_or_else(|| v.get("type"));
        let bad = |e: String| invalid(lang, e);
        // Spanish users type decimal commas.
        let threshold = match v.opt("threshold") {
            None => None,
            Some(x) => Some(
                x.replace(',', ".")
                    .parse::<f64>()
                    .map_err(|_| bad(format!("{}: ?", t(lang, K::Threshold))))?,
            ),
        };
        let query = match alarm_type.as_str() {
            "prometheus" => v.get("promql"),
            "gnocchi_aggregation_by_resources_threshold" => v.get("search"),
            _ => String::new(),
        };
        let rows: Vec<WindowRow> = serde_json::from_str(&v.get("windows")).unwrap_or_default();
        let time_constraints = rows
            .iter()
            .map(WindowRow::constraint)
            .collect::<Result<Vec<_>, _>>()
            .map_err(bad)?;
        let spec = AlarmSpec {
            name: req(v, "name", K::Name, lang)?,
            description: v.get("description"),
            severity: v.get("severity"),
            enabled: v.flag("enabled"),
            repeat_actions: v.flag("repeat_actions"),
            alarm_actions: v.lines("alarm_actions"),
            ok_actions: v.lines("ok_actions"),
            insufficient_data_actions: v.lines("insufficient_data_actions"),
            time_constraints,
            query,
            comparison: v.get("comparison"),
            threshold,
            metric: v.get("metric"),
            metrics: v.lines("metrics"),
            resource_type: v.get("resource_type"),
            resource_id: v.get("resource_id"),
            aggregation: v.get("aggregation"),
            granularity: v.num("granularity").map_err(bad)?,
            evaluation_periods: v.num("evaluation_periods").map_err(bad)?,
            event_type: v.get("event_type"),
            event_query: v.lines("event_query"),
            alarm_type,
        };
        spec.body().map_err(bad)?;
        Ok(match &id {
            Some(id) if recreate => OsAction::AlarmRecreate { id: id.clone(), spec },
            Some(id) => OsAction::AlarmUpdate { id: id.clone(), spec },
            None => OsAction::AlarmCreate(spec),
        })
    })
    .wizard(steps);
    d.warning = warning;
    d
}

/// The *Actions* step's fields.
const ACTION_FIELDS: [&str; 4] = [
    "alarm_actions",
    "ok_actions",
    "insufficient_data_actions",
    "repeat_actions",
];

/// *Set Alarm State*: Aodh's `PUT …/state`, mostly to try the new state's actions. The
/// choice starts on a state other than the current one.
fn set_state_dialog(lang: Lang, a: &AlarmRow) -> Dialog {
    let states = options(
        &[
            ("ok", K::StateOk),
            ("alarm", K::StateAlarm),
            ("insufficient data", K::StateInsufficientData),
        ],
        lang,
    );
    let start = if a.state == "alarm" { "ok" } else { "alarm" };
    let id = a.id.clone();
    let mut d = Dialog::form(
        t(lang, K::SetAlarmState),
        t(lang, K::SetAlarmState),
        vec![
            Field::select("state", t(lang, K::AlarmState), states)
                .value(start)
                .required()
                .help(t(lang, K::AlarmNewStateHelp)),
        ],
        move |v| {
            Ok(OsAction::AlarmSetState {
                id: id.clone(),
                state: v.get("state"),
            })
        },
    );
    d.intro = vec![t(lang, K::SetAlarmStateIntro).into()];
    d.selection = vec![a.name.clone()];
    d
}

/// An alarm's menu (list row and detail page): *Edit Alarm*, *Enable*/*Disable Alarm*, *Set
/// Alarm State* and *Delete Alarm*. Editing and enabling send the whole alarm (Aodh's PUT
/// replaces it), which [`AlarmSpec::body`] can only build for the types the form knows
/// ([`ALARM_TYPES`]); `composite` and other alarms get only the state and delete. With `recreate`
/// (`[alarming] recreate_on_edit`) *Edit Alarm* and *Enable Alarm* replace the alarm with a new one
/// ([`OsAction::AlarmRecreate`]); *Disable Alarm* stays a PUT, as a disabled alarm isn't evaluated.
pub fn alarm_items(lang: Lang, a: &AlarmRow, recreate: bool) -> Vec<MenuItem> {
    let mut items = vec![];
    if ALARM_TYPES.contains(&a.alarm_type.as_str()) {
        let (id, spec) = (a.id.clone(), a.spec.clone());
        items.push(MenuItem::dialog(t(lang, K::EditAlarm), move || {
            alarm_dialog(lang, Some((&id, &spec)), &ALARM_TYPES, recreate)
        }));
        let (id, name, spec, enabled) = (a.id.clone(), a.name.clone(), a.spec.clone(), a.enabled);
        let label = t(lang, if enabled { K::DisableAlarm } else { K::EnableAlarm });
        items.push(MenuItem::dialog(label, move || {
            if recreate && !enabled {
                let spec = AlarmSpec {
                    enabled: true,
                    ..spec.clone()
                };
                Dialog::simple(
                    lang,
                    label,
                    name.clone(),
                    OsAction::AlarmRecreate { id: id.clone(), spec },
                )
                .warning(alarm_recreate_warning(lang, &id))
            } else {
                Dialog::simple(
                    lang,
                    label,
                    name.clone(),
                    OsAction::AlarmSetEnabled {
                        id: id.clone(),
                        enabled: !enabled,
                        spec: spec.clone(),
                    },
                )
            }
        }));
    }
    let row = a.clone();
    items.push(MenuItem::dialog(t(lang, K::SetAlarmState), move || {
        set_state_dialog(lang, &row)
    }));
    let (id, name) = (a.id.clone(), a.name.clone());
    items.push(MenuItem::danger(t(lang, K::DeleteAlarm), move || {
        Dialog::confirm(
            lang,
            t(lang, K::DeleteAlarm),
            name.clone(),
            OsAction::AlarmDelete { id: id.clone() },
        )
    }));
    items
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn alarm_dialog_follows_the_type_and_keeps_what_it_does_not_edit() {
        let create = alarm_dialog(Lang::EsEs, None, &ALARM_TYPES, false);
        assert!(
            create.fields.iter().any(|f| f.name == "type"),
            "the type is chosen on create"
        );
        let a = (create.build)(&vals(&[
            ("name", "cpu"),
            ("type", "prometheus"),
            ("promql", "up"),
            ("comparison", "lt"),
            ("threshold", "0,5"),
            ("severity", "low"),
            ("enabled", "true"),
        ]))
        .unwrap();
        let OsAction::AlarmCreate(spec) = a else {
            panic!("{a:?}")
        };
        assert_eq!(
            (spec.query.as_str(), spec.threshold),
            ("up", Some(0.5)),
            "decimal comma"
        );
        assert!(
            (create.build)(&vals(&[
                ("name", "cpu"),
                ("type", "prometheus"),
                ("promql", "up"),
                ("comparison", "lt"),
                ("severity", "low")
            ]))
            .is_err(),
            "no threshold"
        );
        let existing = AlarmSpec {
            name: "deleted".into(),
            alarm_type: "event".into(),
            severity: "moderate".into(),
            event_type: "compute.instance.delete.end".into(),
            event_query: vec!["traits.instance_id = srv1".into()],
            time_constraints: vec![AlarmTimeConstraint {
                name: "office".into(),
                start: "0 9 * * *".into(),
                duration: Some(3600),
                timezone: None,
                description: None,
            }],
            ..Default::default()
        };
        let edit = alarm_dialog(Lang::EnUs, Some(("a1", &existing)), &ALARM_TYPES, false);
        let names: Vec<_> = edit.fields.iter().map(|f| f.name).collect();
        assert!(
            !names.contains(&"type") && !names.contains(&"threshold") && names.contains(&"event_query"),
            "only the fixed type's fields: {names:?}"
        );
        let event_query = edit.fields.iter().find(|f| f.name == "event_query").unwrap();
        assert_eq!(event_query.default, "traits.instance_id = srv1");
        let windows = edit
            .fields
            .iter()
            .find(|f| f.name == "windows")
            .unwrap()
            .default
            .clone();
        let a = (edit.build)(&vals(&[
            ("name", "deleted"),
            ("event_type", "compute.instance.delete.end"),
            ("event_query", "traits.instance_id = srv1"),
            ("severity", "critical"),
            ("windows", &windows),
        ]))
        .unwrap();
        let OsAction::AlarmUpdate { id, spec } = a else {
            panic!("{a:?}")
        };
        assert_eq!(
            (id.as_str(), spec.alarm_type.as_str(), spec.severity.as_str()),
            ("a1", "event", "critical")
        );
        assert_eq!(
            spec.time_constraints, existing.time_constraints,
            "Aodh's PUT replaces the alarm: constraints go back"
        );
        for d in [&create, &edit] {
            let bare: Vec<_> = d.fields.iter().filter(|f| f.help.is_none()).map(|f| f.name).collect();
            assert!(bare.is_empty(), "every alarm field has a help text: {bare:?}");
        }
        let tipped = |d: &Dialog| {
            d.fields
                .iter()
                .filter(|f| f.tip.is_some())
                .map(|f| f.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            tipped(&create),
            [
                "type",
                "promql",
                "metric",
                "resource_type",
                "resource_id",
                "metrics",
                "search",
                "event_type",
                "event_query",
                "aggregation",
                "comparison",
                "threshold",
                "granularity",
                "evaluation_periods",
                "alarm_actions"
            ],
            "the complex fields explain themselves behind an (i)"
        );
        // Markup that doesn't pair up would show as raw `*` or backticks.
        use crate::components::widgets::{TipBlock, TipInline, tip_blocks, tip_inline};
        fn raw(parts: &[TipInline]) -> bool {
            parts.iter().any(|p| match p {
                TipInline::Text(t) => t.contains('`') || t.contains('*'),
                TipInline::Bold(i) | TipInline::Italic(i) => raw(i),
                TipInline::Code(_) => false,
            })
        }
        for lang in Lang::ALL {
            for f in alarm_dialog(lang, None, &ALARM_TYPES, false)
                .fields
                .iter()
                .filter_map(|f| f.tip.as_deref())
            {
                for b in tip_blocks(f) {
                    let lines = match b {
                        TipBlock::Para(p) => vec![p],
                        TipBlock::List(items) => items,
                        TipBlock::Code(_) => vec![],
                    };
                    for l in lines {
                        assert!(!raw(&tip_inline(&l)), "{lang:?}: unpaired markup in {l:?}");
                    }
                }
            }
        }
    }

    fn row(alarm_type: &str, state: &str, enabled: bool) -> AlarmRow {
        AlarmRow {
            id: "a1".into(),
            name: "cpu".into(),
            description: None,
            alarm_type: alarm_type.into(),
            state: state.into(),
            state_reason: None,
            state_since: None,
            severity: Some("low".into()),
            enabled,
            condition: "-".into(),
            updated: None,
            spec: AlarmSpec {
                name: "cpu".into(),
                alarm_type: alarm_type.into(),
                enabled,
                ..Default::default()
            },
        }
    }

    #[test]
    fn recreate_on_edit_replaces_the_alarm_and_warns_first() {
        let l = Lang::EnUs;
        let a = row("prometheus", "ok", true);
        let off = dialog_of(&alarm_items(l, &a, false), "Edit Alarm");
        assert!(off.warning.is_none(), "an in-place edit needs no warning");

        let edit = dialog_of(&alarm_items(l, &a, true), "Edit Alarm");
        assert_eq!(
            edit.warning.as_deref(),
            Some(
                "The new alarm gets a new ID: update anything that refers to a1. Its history starts empty and its \
                 state starts as Insufficient data."
            )
        );
        assert_eq!(edit.submit, "Save");
        let values = vals(&[
            ("name", "cpu"),
            ("severity", "low"),
            ("promql", "up"),
            ("comparison", "gt"),
            ("threshold", "80"),
        ]);
        let OsAction::AlarmRecreate { id, spec } = (edit.build)(&values).unwrap() else {
            panic!()
        };
        assert_eq!((id.as_str(), spec.name.as_str()), ("a1", "cpu"));

        let disabled = row("prometheus", "ok", false);
        let enable = dialog_of(&alarm_items(l, &disabled, true), "Enable Alarm");
        assert!(enable.warning.is_some());
        let OsAction::AlarmRecreate { id, spec } = (enable.build)(&vals(&[])).unwrap() else {
            panic!()
        };
        assert_eq!((id.as_str(), spec.enabled, spec.name.as_str()), ("a1", true, "cpu"));

        let disable = dialog_of(&alarm_items(l, &a, true), "Disable Alarm");
        assert!(disable.warning.is_none(), "a disabled alarm isn't evaluated anyway");
        assert!(matches!(
            (disable.build)(&vals(&[])).unwrap(),
            OsAction::AlarmSetEnabled { enabled: false, .. }
        ));
    }

    #[test]
    fn a_wizard_built_query_is_what_aodh_gets() {
        let create = alarm_dialog(Lang::EnUs, None, &ALARM_TYPES, false);
        let promql = create.fields.iter().find(|f| f.name == "promql").unwrap();
        assert!(matches!(promql.kind, crate::components::dialog::Kind::PromqlWizard));
        let wizard = PromWizard {
            metric: PromMetric::Cpu,
            scope: PromScope::Instances(vec!["srv1".into(), "srv2".into()]),
            combine: PromCombine::Max,
            window_min: 10,
        };
        let query = wizard.to_query().unwrap();
        let values = vals(&[
            ("name", "cpu"),
            ("type", "prometheus"),
            ("promql", &query),
            ("comparison", "gt"),
            ("threshold", "80"),
            ("severity", "low"),
            ("enabled", "true"),
        ]);
        let OsAction::AlarmCreate(spec) = (create.build)(&values).unwrap() else {
            panic!()
        };
        assert_eq!(
            spec.body().unwrap()["prometheus_rule"],
            serde_json::json!({
                "query": "max(rate(ceilometer_cpu{resource=~\"srv1|srv2\"}[10m])) / 10000000",
                "comparison_operator": "gt",
                "threshold": 80.0,
            })
        );
        // The threshold's unit follows the wizard's metric, and only for prometheus.
        assert_eq!(threshold_unit(&values.0), Some("%"));
        assert_eq!(
            threshold_unit(&vals(&[("type", "prometheus"), ("promql", "up")]).0),
            None
        );
        assert_eq!(
            threshold_unit(&vals(&[("type", "gnocchi_resources_threshold"), ("promql", &query)]).0),
            None
        );
        // On edit there is no type field: the alarm's query decides.
        assert_eq!(threshold_unit(&vals(&[("promql", &query)]).0), Some("%"));
    }

    #[test]
    fn alarm_menu_follows_the_type_and_the_state() {
        let l = Lang::EnUs;
        let labels = |a: &AlarmRow| {
            alarm_items(l, a, false)
                .into_iter()
                .map(|i| i.label)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            labels(&row("prometheus", "ok", true)),
            ["Edit Alarm", "Disable Alarm", "Set Alarm State", "Delete Alarm"]
        );
        assert_eq!(labels(&row("event", "ok", false))[1], "Enable Alarm");
        assert_eq!(
            labels(&row("composite", "ok", true)),
            ["Set Alarm State", "Delete Alarm"],
            "the whole-alarm PUT can't be built for types the form doesn't know"
        );

        let a = row("prometheus", "ok", true);
        let toggle = dialog_of(&alarm_items(l, &a, false), "Disable Alarm");
        assert!(!toggle.danger);
        let OsAction::AlarmSetEnabled { id, enabled, spec } = (toggle.build)(&vals(&[])).unwrap() else {
            panic!()
        };
        assert_eq!((id.as_str(), enabled, spec.name.as_str()), ("a1", false, "cpu"));

        let state = dialog_of(&alarm_items(l, &a, false), "Set Alarm State");
        assert_eq!(state.fields[0].default, "alarm", "starts on another state");
        assert_eq!(
            dialog_of(
                &alarm_items(l, &row("prometheus", "alarm", true), false),
                "Set Alarm State"
            )
            .fields[0]
                .default,
            "ok"
        );
        assert_eq!(
            (state.build)(&vals(&[("state", "insufficient data")])).unwrap(),
            OsAction::AlarmSetState {
                id: "a1".into(),
                state: "insufficient data".into()
            }
        );

        let delete = dialog_of(&alarm_items(l, &a, false), "Delete Alarm");
        assert!(delete.danger && delete.selection == ["cpu"]);
        assert_eq!(
            (delete.build)(&vals(&[])).unwrap(),
            OsAction::AlarmDelete { id: "a1".into() }
        );
    }

    #[test]
    fn the_alarm_wizard_has_four_steps_and_edits_the_windows() {
        let create = alarm_dialog(Lang::EnUs, None, &ALARM_TYPES, false);
        let steps: Vec<_> = create.steps.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(steps, ["Alarm", "Condition", "Actions", "Schedule"]);
        let named: Vec<&str> = create.steps.iter().flat_map(|s| s.fields.iter().copied()).collect();
        for f in &create.fields {
            assert!(named.contains(&f.name), "{} is in a step", f.name);
        }
        assert!(create.steps[1].fields.contains(&"type") && create.steps[1].fields.contains(&"promql"));
        // A window from the Schedule step reaches Aodh as a constraint.
        let rows = serde_json::to_string(&[WindowRow {
            timezone: "Europe/Madrid".into(),
            ..WindowRow::new("office")
        }])
        .unwrap();
        let a = (create.build)(&vals(&[
            ("name", "cpu"),
            ("type", "prometheus"),
            ("promql", "up"),
            ("comparison", "gt"),
            ("threshold", "80"),
            ("severity", "low"),
            ("windows", &rows),
        ]))
        .unwrap();
        let OsAction::AlarmCreate(spec) = a else {
            panic!("{a:?}")
        };
        assert_eq!(
            spec.time_constraints,
            [AlarmTimeConstraint {
                name: "office".into(),
                start: "0 9 * * 1-5".into(),
                duration: Some(32_400),
                timezone: Some("Europe/Madrid".into()),
                description: None,
            }]
        );
        let twice = serde_json::to_string(&[WindowRow::new("a"), WindowRow::new("a")]).unwrap();
        assert!(
            (create.build)(&vals(&[
                ("name", "cpu"),
                ("type", "prometheus"),
                ("promql", "up"),
                ("comparison", "gt"),
                ("threshold", "80"),
                ("severity", "low"),
                ("windows", &twice),
            ]))
            .is_err(),
            "Aodh refuses two windows with one name"
        );
        // On edit, no type cards: the Condition step has only the alarm's own fields.
        let existing = AlarmSpec {
            name: "x".into(),
            alarm_type: "gnocchi_resources_threshold".into(),
            severity: "low".into(),
            ..Default::default()
        };
        let edit = alarm_dialog(Lang::EnUs, Some(("a1", &existing)), &ALARM_TYPES, false);
        assert!(!edit.steps[1].fields.contains(&"type") && edit.steps[1].fields.contains(&"granularity"));
        assert!(!edit.steps[1].fields.contains(&"promql"));
    }

    #[test]
    fn create_offers_only_the_cloud_s_alarm_types() {
        let d = alarm_dialog(Lang::EnUs, None, &["prometheus", "event"], false);
        let ty = d.fields.iter().find(|f| f.name == "type").unwrap();
        let crate::components::dialog::Kind::Select(Source::Static(cards)) = &ty.kind else {
            panic!()
        };
        let cards: Vec<&str> = cards.iter().map(|(v, _)| v.as_str()).collect();
        assert_eq!(cards, ["prometheus", "event"]);
        let d = alarm_dialog(Lang::EnUs, None, &["event"], false);
        assert_eq!(
            d.fields.iter().find(|f| f.name == "type").unwrap().default,
            "event",
            "starts on the first offered"
        );
    }
}
