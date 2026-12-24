// SPDX-License-Identifier: Apache-2.0

//! Shell and component CSS. Refers only to tokens from [`super::tokens`].

pub const CSS: &str = r#"
*, *::before, *::after { box-sizing: border-box; }
html, body { margin:0; padding:0; height:100%; }
body {
  font-family: var(--font-sans); font-size: var(--fs-300); line-height:1.5;
  color: var(--text-1); background: var(--canvas);
  -webkit-font-smoothing: antialiased; text-rendering: optimizeLegibility;
}
:focus-visible { outline:2px solid var(--focus); outline-offset:2px; border-radius:var(--r-sm); }
::-webkit-scrollbar { width:10px; height:10px; }
::-webkit-scrollbar-thumb { background: var(--line-strong); border-radius:var(--r-full); border:3px solid transparent; background-clip:content-box; }
::-webkit-scrollbar-track { background: transparent; }

.shell { display:grid; grid-template-columns: var(--sidebar-w,248px) 1fr; height:100vh; overflow:hidden; }
.shell.collapsed { --sidebar-w: 72px; }

.sidebar {
  background: var(--sidebar); color: var(--sidebar-ink);
  display:flex; flex-direction:column; gap:var(--sp-1);
  padding: var(--sp-4) var(--sp-3); overflow-y:auto;
  border-right:1px solid rgba(255,255,255,.06);
}
.brand { display:flex; align-items:center; gap:var(--sp-3); padding:var(--sp-2) var(--sp-2) var(--sp-4); }
.brand-mark {
  width:30px; height:30px; flex:none; border-radius:9px;
  background: linear-gradient(140deg, var(--accent), #8f5bff);
  box-shadow: 0 4px 14px rgba(91,108,255,.45);
  display:grid; place-items:center; color:#fff; font-weight:700; font-size:13px;
}
.brand-name { color:#fff; font-weight:600; letter-spacing:.2px; white-space:nowrap; }
.brand-name small { display:block; color:var(--sidebar-ink); font-weight:400; font-size:11px; }
.nav-group { font-size:11px; text-transform:uppercase; letter-spacing:.08em; color:#5f6a7d; padding:var(--sp-4) var(--sp-3) var(--sp-1); }
.nav-link {
  display:flex; align-items:center; gap:var(--sp-3); padding:9px var(--sp-3);
  border-radius:var(--r-md); color:var(--sidebar-ink); text-decoration:none;
  font-size:var(--fs-300); position:relative; overflow:hidden;
}
.nav-link .ico { width:18px; flex:none; opacity:.85; }
.nav-link:hover { background: rgba(255,255,255,.06); color:#fff; }
.nav-link.active { background: rgba(122,140,255,.18); color:#fff; font-weight:500; }
.nav-link.active::before {
  content:""; position:absolute; left:0; top:22%; bottom:22%; width:3px;
  border-radius:0 3px 3px 0; background: var(--accent);
}
.nav-count { margin-left:auto; font-size:11px; padding:1px 7px; border-radius:var(--r-full); background:rgba(255,255,255,.10); }

.main { display:flex; flex-direction:column; min-width:0; }
.topbar {
  height:60px; flex:none; display:flex; align-items:center; gap:var(--sp-3);
  padding:0 var(--sp-5); background:var(--surface); border-bottom:1px solid var(--line);
}
.crumbs { color:var(--text-2); font-size:var(--fs-200); display:flex; align-items:center; gap:var(--sp-2); }
.crumbs b { color:var(--text-1); font-weight:600; }
.spacer { flex:1; }
.search {
  display:flex; align-items:center; gap:var(--sp-2); height:34px; padding:0 var(--sp-3);
  border:1px solid var(--line); border-radius:var(--r-md); background:var(--canvas);
  color:var(--text-3); min-width:220px;
}
.search input { border:0; background:transparent; outline:none; color:var(--text-1); font:inherit; width:100%; }
kbd { font-family:var(--font-mono); font-size:11px; padding:1px 5px; border:1px solid var(--line-strong); border-bottom-width:2px; border-radius:5px; color:var(--text-2); }

.content { flex:1; overflow-y:auto; padding: var(--sp-5); }
.page-head { display:flex; align-items:flex-end; gap:var(--sp-4); margin-bottom:var(--sp-5); flex-wrap:wrap; }
.page-head h1 { margin:0; font-size:var(--fs-600); letter-spacing:-.02em; }
.page-head p { margin:2px 0 0; color:var(--text-2); font-size:var(--fs-200); }

.grid { display:grid; gap:var(--sp-4); }
.grid.kpi { grid-template-columns: repeat(auto-fit, minmax(210px,1fr)); }
.grid.two { grid-template-columns: repeat(auto-fit, minmax(330px,1fr)); }

.card {
  background:var(--surface); border:1px solid var(--line); border-radius:var(--r-lg);
  padding:var(--sp-4); box-shadow:var(--shadow-1); min-width:0;
}
.card h3 { margin:0 0 var(--sp-3); font-size:var(--fs-300); font-weight:600; }
.card .sub { color:var(--text-2); font-size:var(--fs-200); }
.kpi-value { font-size:var(--fs-700); font-weight:650; letter-spacing:-.03em; line-height:1.1; font-variant-numeric: tabular-nums; }
.kpi-delta { font-size:var(--fs-200); font-weight:500; }
.kpi-delta.up { color:var(--s-ok); } .kpi-delta.down { color:var(--s-err); }

.pill {
  display:inline-flex; align-items:center; gap:6px; height:22px; padding:0 9px;
  border-radius:var(--r-full); font-size:12px; font-weight:500; white-space:nowrap;
}
.pill .dot { width:6px; height:6px; border-radius:50%; background:currentColor; flex:none; }
.pill.ok   { background:var(--s-ok-soft);   color:var(--s-ok); }
.pill.warn { background:var(--s-warn-soft); color:var(--s-warn); }
.pill.err  { background:var(--s-err-soft);  color:var(--s-err); }
.pill.info { background:var(--s-info-soft); color:var(--s-info); }
.pill.idle { background:var(--s-idle-soft); color:var(--s-idle); }

.btn {
  display:inline-flex; align-items:center; justify-content:center; gap:var(--sp-2);
  height:34px; padding:0 var(--sp-4); border-radius:var(--r-md); font:inherit; font-weight:500;
  border:1px solid var(--line-strong); background:var(--surface); color:var(--text-1);
  cursor:pointer; white-space:nowrap; user-select:none;
}
.btn:hover { border-color:var(--accent); color:var(--accent-ink); }
.btn.primary { background:var(--accent); border-color:var(--accent); color:#fff; box-shadow:var(--shadow-1); }
.btn.primary:hover { background:var(--b-600); color:#fff; }
.btn.ghost { border-color:transparent; background:transparent; color:var(--text-2); }
.btn.ghost:hover { background:var(--sunken); color:var(--text-1); }
.btn.danger { color:var(--s-err); border-color:var(--s-err); background:transparent; }
.btn[disabled] { opacity:.5; cursor:not-allowed; }
.btn.sm { height:28px; padding:0 var(--sp-3); font-size:var(--fs-200); }

table.tbl { width:100%; border-collapse:separate; border-spacing:0; font-size:var(--fs-200); }
table.tbl th {
  text-align:left; font-weight:500; color:var(--text-2); padding:0 var(--sp-3) var(--sp-2);
  border-bottom:1px solid var(--line); white-space:nowrap; font-size:12px;
}
table.tbl td { padding:var(--sp-3); border-bottom:1px solid var(--line); vertical-align:middle; }
table.tbl tbody tr { cursor:pointer; }
table.tbl tbody tr:hover td { background: var(--accent-soft); }
.num { font-variant-numeric: tabular-nums; text-align:right; }
.mono { font-family:var(--font-mono); }

/* Equal-width columns: the sliding .tab-ink is positioned as a percentage of the
   row (width 100/n, translate 100%*on), so any gap or auto-sizing here desyncs it. */
.tabs { display:grid; grid-auto-flow:column; grid-auto-columns:1fr; position:relative;
  border-bottom:1px solid var(--line); margin-bottom:var(--sp-4); }
.tab {
  appearance:none; border:0; background:transparent; padding:9px var(--sp-3); font:inherit;
  text-align:left; color:var(--text-2); cursor:pointer; border-radius:var(--r-sm) var(--r-sm) 0 0;
}
.tab:hover { color:var(--text-1); background:var(--sunken); }
.tab.on { color:var(--accent-ink); font-weight:500; }
.tab-ink {
  position:absolute; bottom:-1px; height:2px; background:var(--accent); border-radius:2px;
  transition: transform var(--t-slow) var(--ease-spring,cubic-bezier(.2,.9,.25,1)), width var(--t-slow) var(--ease-spring,cubic-bezier(.2,.9,.25,1));
  pointer-events:none;
}

.chips { display:flex; gap:var(--sp-2); flex-wrap:wrap; }
.chip {
  height:28px; padding:0 var(--sp-3); border-radius:var(--r-full); border:1px solid var(--line);
  background:var(--surface); color:var(--text-2); font-size:var(--fs-200); cursor:pointer;
  display:inline-flex; align-items:center; gap:6px;
}
.chip.on { background:var(--accent); border-color:var(--accent); color:#fff; }

.stack { display:flex; flex-direction:column; gap:var(--sp-3); }
.row { display:flex; align-items:center; gap:var(--sp-3); }
.wrap { flex-wrap:wrap; }
.empty { text-align:center; padding:var(--sp-8) var(--sp-4); color:var(--text-3); }

.term {
  background:#0b0e13; color:#d5e0f0; font-family:var(--font-mono); font-size:12.5px; line-height:1.65;
  border-radius:var(--r-md); padding:var(--sp-4); min-height:260px; overflow:auto;
  border:1px solid #1c222b; white-space:pre-wrap; word-break:break-all;
}
.term .p  { color:#7b8bff; } .term .ok { color:#4ade80; } .term .er { color:#f87171; } .term .dim { color:#64748b; }

.avatar { width:30px; height:30px; border-radius:50%; background:var(--accent-soft); color:var(--accent-ink); display:grid; place-items:center; font-size:12px; font-weight:600; flex:none; }
.divider { height:1px; background:var(--line); margin:var(--sp-3) 0; }
.tiny { font-size:11px; color:var(--text-3); }
.badge-live { display:inline-flex; align-items:center; gap:5px; font-size:11px; color:var(--s-ok); }
.badge-live .dot { width:6px; height:6px; border-radius:50%; background:var(--s-ok); }

@media (max-width: 900px) {
  .shell { grid-template-columns: 0 1fr; }
  .sidebar { position:fixed; z-index:20; inset:0 auto 0 0; width:248px; transform:translate3d(-100%,0,0); transition: transform var(--t-slow) var(--ease-decelerate); }
  .shell.open .sidebar { transform:none; box-shadow: var(--shadow-3); }
  .search { min-width:0; }
}

/* ── app-level additions (shell chrome, data display, demo playground) ───────── */
.app { min-height:100vh; }
.content > .m-route { animation: m-route-in var(--t-slow) var(--ease-decelerate) both; }
.side-foot { margin-top:auto; display:flex; flex-direction:column; gap:6px; padding:var(--sp-3); border-top:1px solid rgba(255,255,255,.07); }
.kbd-hint { border:1px solid var(--line); padding:2px 6px; border-radius:var(--r-sm); }

/* bar sparkline: scaleY only, so 24 bars cost nothing on first paint */
.bars { display:flex; align-items:flex-end; gap:2px; width:100%; margin-top:var(--sp-3); }
.bar {
  flex:1; min-width:2px; height:100%; border-radius:2px; transform-origin:bottom;
  transform:scaleY(0); background:var(--line-strong); opacity:.85;
  transition: transform var(--t-slow) var(--ease-decelerate), opacity var(--t-fast) linear;
}
.bar.tone-ok   { background:linear-gradient(180deg, var(--accent), color-mix(in srgb, var(--accent) 45%, transparent)); }
.bar.tone-warn { background:linear-gradient(180deg, var(--s-warn), color-mix(in srgb, var(--s-warn) 40%, transparent)); }
.bars:hover .bar { opacity:.6; }
.bars .bar:hover { opacity:1; transform:scaleY(1) !important; }

.kpi-top { display:flex; align-items:center; justify-content:space-between; gap:var(--sp-2); margin-bottom:var(--sp-2); }
.unit { font-size:var(--fs-300); font-weight:500; color:var(--text-2); margin-left:4px; }

.task { display:grid; grid-template-columns:auto 1fr; gap:var(--sp-3); align-items:center; padding:var(--sp-2) 0; border-bottom:1px dashed var(--line); }
.task:last-child { border-bottom:0; }
.task-body { display:flex; flex-direction:column; gap:6px; min-width:0; }
.mini-list { display:flex; flex-direction:column; }
.mini { display:grid; grid-template-columns:1fr auto auto; gap:var(--sp-3); align-items:center; padding:9px var(--sp-2); border-radius:var(--r-sm); cursor:pointer; transition: background-color var(--t-fast) var(--ease-standard); }
.mini:hover { background:var(--accent-soft); }
.mini .name { color:var(--text-1); }
.card.wide { grid-column:1/-1; }

.vt { font-size:10px; font-weight:700; letter-spacing:.04em; padding:2px 6px; border-radius:var(--r-sm); background:var(--sunken); color:var(--text-2); }
.usage { display:flex; gap:4px; justify-content:flex-end; }
.usage-bar { width:34px; height:5px; background:var(--sunken); border-radius:var(--r-full); overflow:hidden; }
.u-fill { height:100%; width:100%; border-radius:var(--r-full); background:var(--accent); transform-origin:left; transform:scaleX(0); transition: transform var(--t-slow) var(--ease-decelerate); }
.u-fill.mem { background:var(--s-info); }

/* Determinate task bar. The track lives in the motion layer (.m-bar-track); the
   fill is a scaleX'd element so a progress change never triggers layout. */
.p-fill { position:absolute; inset:0; border-radius:var(--r-full); transform-origin:left;
  transform:scaleX(0); transition: transform var(--t-slow) var(--ease-decelerate); }
.p-fill-ok   { background:var(--s-ok); }
.p-fill-warn { background:var(--s-warn); }
.p-fill-err  { background:var(--s-err); }
.p-fill-info { background:var(--s-info); }
.p-fill-accent { background:var(--accent); }

.kv { display:flex; flex-direction:column; gap:var(--sp-2); }
.kv-row { display:flex; justify-content:space-between; gap:var(--sp-4); padding-bottom:var(--sp-2); border-bottom:1px dashed var(--line); }
.kv-row:last-child { border-bottom:0; padding-bottom:0; }
.gauges { display:flex; gap:var(--sp-4); justify-content:space-around; margin-bottom:var(--sp-3); }
.gauge { display:flex; flex-direction:column; align-items:center; gap:2px; position:relative; }
.gauge svg { transform:rotate(-90deg); }
.g-track { fill:none; stroke:var(--sunken); stroke-width:6; }
.g-fill { fill:none; stroke-width:6; stroke-linecap:round; transition: stroke-dasharray var(--t-deliberate) var(--ease-decelerate); }
.g-ok { stroke:var(--s-ok); } .g-warn { stroke:var(--s-warn); } .g-err { stroke:var(--s-err); }
.g-text { position:absolute; top:16px; left:0; right:0; text-align:center; font-size:14px; font-weight:650; font-variant-numeric:tabular-nums; }
.g-unit { font-size:9px; color:var(--text-3); }

.toasts { position:fixed; top:var(--sp-4); left:50%; transform:translateX(-50%); z-index:60; display:flex; flex-direction:column; gap:var(--sp-2); pointer-events:none; }
.toast { padding:9px var(--sp-4); border-radius:var(--r-md); font-size:var(--fs-200); box-shadow:var(--shadow-3); border:1px solid var(--line); background:var(--surface); color:var(--text-1); }
.toast-ok  { border-color:var(--s-ok);  color:var(--s-ok); }
.toast-err { border-color:var(--s-err); color:var(--s-err); }
.toast-warn{ border-color:var(--s-warn);color:var(--s-warn); }

.term .line { display:block; }
.term .fresh { filter: brightness(1.15); }
.term b, .term .bold { font-weight:600; }

.login { min-height:100vh; display:grid; place-items:center; background:radial-gradient(1200px 600px at 50% -10%, rgba(91,108,255,.20), transparent 70%), var(--canvas); padding:var(--sp-4); }
.login-card { width:min(400px,100%); display:flex; flex-direction:column; gap:var(--sp-3); box-shadow:var(--shadow-3); }
.login-card h1 { margin:0; font-size:var(--fs-500); }
.brand-mark.big { width:44px; height:44px; border-radius:13px; font-size:18px; }
.field { display:flex; flex-direction:column; gap:5px; font-size:var(--fs-200); color:var(--text-2); }
.field input { height:38px; padding:0 var(--sp-3); border:1px solid var(--line-strong); border-radius:var(--r-md); background:var(--surface); color:var(--text-1); font:inherit; transition: border-color var(--t-fast) var(--ease-standard), box-shadow var(--t-fast) var(--ease-standard); }
.field input:focus { outline:none; border-color:var(--accent); box-shadow:0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent); }
.altcha { border:1px dashed var(--line-strong); border-radius:var(--r-md); padding:var(--sp-3); font-size:11px; color:var(--text-3); background:var(--sunken); }
.btn.wide { width:100%; }
.spinner { display:inline-block; }

.demo-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(92px,1fr)); gap:var(--sp-2); }
.demo { height:52px; display:grid; place-items:center; border-radius:var(--r-md); background:var(--accent-soft); color:var(--accent-ink); font-size:11px; border:1px solid var(--line); }
.empty { display:flex; flex-direction:column; align-items:center; gap:var(--sp-2); font-size:var(--fs-400); }
.empty div { font-size:var(--fs-200); }

"#;
