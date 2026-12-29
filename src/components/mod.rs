//! Shared UI pieces used by the pages: layout and navigation, `DataTable`, the dialog engine,
//! the per-resource actions (`ops`), widgets, and the pure models behind the Heat and topology
//! drawings. Compiled for both `ssr` and `hydrate`; writes leave only as `OsAction`s
//! (AGENTS.md §1.2).

pub mod assignment_rows;
pub mod controls;
pub mod datetime;
pub mod dialog;
pub mod flow;
pub mod heat_icons;
pub mod hot;
pub mod hot_icons;
pub mod jobs;
pub mod layout;
pub mod lb_diagram;
pub mod leave;
pub mod member_rows;
pub mod mistica_icons;
pub mod nav;
pub mod ops;
pub mod pager;
pub mod pick;
pub mod promql_wizard;
pub mod resize;
pub mod reveal;
pub mod row_icons;
pub mod select;
pub mod stack_graph;
pub mod table;
pub mod time_windows;
pub mod topo_canvas;
pub mod topo_layout;
pub mod upload;
pub mod widgets;
