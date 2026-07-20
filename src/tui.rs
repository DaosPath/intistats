//! Dashboard live a pantalla completa con controles interactivos.

use crate::format::bytes;
use crate::logic::{
    clamp_scroll, disk_severity, help_text, prepare_proc_view, scroll_offset, visible_range,
    DiskSeverity, SortKey, ThemeId,
};
use crate::state::AppState;
use crate::theme::Palette;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, Gauge, Paragraph, Row, Table, Wrap,
};
use ratatui::{DefaultTerminal, Frame};
use std::io::{self, stdout};
use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, System};

pub struct LiveOptions {
    pub interval: Duration,
    pub iterations: u64,
    pub top_n: usize,
    pub theme: ThemeId,
    pub lang: crate::i18n::Lang,
    pub splash: bool,
    pub profile_name: String,
    pub probe_gpu: bool,
    pub probe_sensors: bool,
    pub dense: bool,
}

enum InputMode {
    Normal,
    Filter,
}

/// Entra en pantalla completa y corre el dashboard live.
pub fn run_live(opts: LiveOptions) -> io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, opts);
    ratatui::restore();
    let _ = disable_raw_mode();
    let _ = stdout().execute(LeaveAlternateScreen);
    result
}

fn run_loop(terminal: &mut DefaultTerminal, opts: LiveOptions) -> io::Result<()> {
    let mut sys = System::new_all();
    sys.refresh_all();
    std::thread::sleep(Duration::from_millis(150));

    let mut disks = Disks::new_with_refreshed_list();
    let mut networks = Networks::new_with_refreshed_list();
    let mut state = AppState::new(
        opts.top_n,
        opts.theme,
        opts.lang,
        opts.splash,
        &opts.profile_name,
    );
    state.sensors = crate::sensors::SensorSnapshot::probe();
    state.gpu = crate::gpu::GpuSnapshot::probe();
    state.battery = crate::snapshot::probe_battery();
    state.refresh(
        &mut sys,
        &mut disks,
        &mut networks,
        opts.probe_gpu,
        opts.probe_sensors,
    );

    let mut last_tick = Instant::now();
    let mut frames: u64 = 0;
    let finite = opts.iterations > 0;
    let mut mode = InputMode::Normal;
    let mut status_msg = String::new();
    let dense = opts.dense;

    loop {
        let pal = Palette::for_theme(state.theme);
        terminal.draw(|f| draw(f, &state, &pal, &mode, &status_msg, dense))?;
        frames += 1;

        if finite && frames >= opts.iterations {
            break;
        }

        let timeout = opts
            .interval
            .saturating_sub(last_tick.elapsed())
            .max(Duration::from_millis(16));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                // Confirm kill takes priority
                if state.kill_confirm.is_some() {
                    match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            match state.try_kill_selected(&mut sys) {
                                Ok(m) => status_msg = m,
                                Err(e) => status_msg = e,
                            }
                            state.kill_confirm = None;
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                            state.kill_confirm = None;
                            status_msg = "kill cancelado".into();
                        }
                        _ => {}
                    }
                    continue;
                }

                match mode {
                    InputMode::Filter => match key.code {
                        KeyCode::Esc => {
                            mode = InputMode::Normal;
                        }
                        KeyCode::Enter => {
                            mode = InputMode::Normal;
                            state.selected = 0;
                        }
                        KeyCode::Backspace => {
                            state.filter.pop();
                            state.selected = 0;
                        }
                        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                            state.filter.push(c);
                            state.selected = 0;
                        }
                        _ => {}
                    },
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Esc if state.show_help => state.show_help = false,
                        KeyCode::Esc => break,
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            break
                        }
                        KeyCode::Char(' ') => {
                            state.paused = !state.paused;
                            status_msg = if state.paused {
                                "PAUSADO".into()
                            } else {
                                "live".into()
                            };
                        }
                        KeyCode::Char('p') => {
                            state.sort = SortKey::Cpu;
                            status_msg = "sort: CPU".into();
                        }
                        KeyCode::Char('m') => {
                            state.sort = SortKey::Mem;
                            status_msg = "sort: MEM".into();
                        }
                        KeyCode::Char('n') => {
                            state.sort = SortKey::Name;
                            status_msg = "sort: NAME".into();
                        }
                        KeyCode::Char('/') => {
                            mode = InputMode::Filter;
                            status_msg = "filtro…".into();
                        }
                        KeyCode::Char('t') => {
                            state.theme = state.theme.next();
                            status_msg = format!("tema: {}", state.theme.name());
                        }
                        KeyCode::Char('?') | KeyCode::Char('h') => {
                            state.show_help = !state.show_help;
                        }
                        KeyCode::Char('k') => {
                            let view =
                                prepare_proc_view(&state.procs, &state.filter, state.sort);
                            if let Some(row) = view.get(state.selected) {
                                state.kill_confirm = Some(row.pid.clone());
                                status_msg = format!(
                                    "¿Matar {} ({})? y/n",
                                    row.name, row.pid
                                );
                            }
                        }
                        KeyCode::Up => {
                            if state.selected > 0 {
                                state.selected -= 1;
                            }
                        }
                        KeyCode::Down => {
                            let len =
                                prepare_proc_view(&state.procs, &state.filter, state.sort).len();
                            if state.selected + 1 < len {
                                state.selected += 1;
                            }
                        }
                        KeyCode::PageUp => {
                            state.selected = state.selected.saturating_sub(10);
                        }
                        KeyCode::PageDown => {
                            let len =
                                prepare_proc_view(&state.procs, &state.filter, state.sort).len();
                            state.selected = clamp_scroll(state.selected + 10, len);
                        }
                        _ => {}
                    },
                }
            }
        }

        if last_tick.elapsed() >= opts.interval {
            state.refresh(
                &mut sys,
                &mut disks,
                &mut networks,
                opts.probe_gpu,
                opts.probe_sensors,
            );
            last_tick = Instant::now();
        }
    }
    Ok(())
}

fn draw(
    f: &mut Frame,
    s: &AppState,
    pal: &Palette,
    mode: &InputMode,
    status: &str,
    dense: bool,
) {
    let area = f.area();
    f.render_widget(
        Block::default().style(Style::default().bg(pal.bg).fg(pal.text)),
        area,
    );

    if s.splash_frames > 0 {
        draw_splash(f, area, pal);
        return;
    }

    // CPU row un poco más alta → trend con más resolución vertical.
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Percentage(if dense { 26 } else { 30 }),
            Constraint::Percentage(if dense { 18 } else { 20 }),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(f, root[0], s, pal);
    draw_cpu_row(f, root[1], s, pal);
    draw_mid_row(f, root[2], s, pal);
    draw_bottom(f, root[3], s, pal);
    draw_footer(f, root[4], s, pal, mode, status);

    if s.show_help {
        draw_help_overlay(f, area, s, pal);
    }
    if s.kill_confirm.is_some() {
        draw_confirm(f, area, s, pal, status);
    }
}

fn draw_splash(f: &mut Frame, area: Rect, pal: &Palette) {
    let block = Block::default()
        .style(Style::default().bg(pal.bg).fg(pal.accent));
    f.render_widget(block, area);
    let msg = format!(
        "{}\n   {}  v{}\n   {}\n\n   loading…\n",
        pal.splash_art(),
        pal.brand,
        env!("CARGO_PKG_VERSION"),
        pal.tagline,
    );
    let p = Paragraph::new(msg)
        .style(
            Style::default()
                .fg(pal.accent)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(p, area);
}

fn draw_header(f: &mut Frame, area: Rect, s: &AppState, pal: &Palette) {
    let border = if s.alerts.any() {
        pal.alert_border()
    } else {
        pal.border_focus()
    };
    let title = pal.decorate_title(&format!(
        "{} v{} · {}",
        pal.brand,
        env!("CARGO_PKG_VERSION"),
        s.theme.name()
    ));
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(pal.border_type())
        .border_style(border)
        .style(Style::default().bg(pal.panel))
        .title(Span::styled(title, pal.title()));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut alert_bits = Vec::new();
    if s.alerts.cpu {
        alert_bits.push("CPU!");
    }
    if s.alerts.mem {
        alert_bits.push("RAM!");
    }
    if s.alerts.gpu_temp {
        alert_bits.push("GPU°!");
    }
    if s.alerts.disk {
        alert_bits.push("DISK!");
    }
    let alert = if alert_bits.is_empty() {
        String::new()
    } else {
        format!("  ⚠ {}", alert_bits.join(" "))
    };

    let pause = if s.paused { "  [PAUSED]" } else { "" };
    let line = Line::from(vec![
        Span::styled(&s.host, pal.value_bold()),
        Span::styled("  ·  ", pal.label()),
        Span::styled(&s.os, pal.value()),
        Span::styled("  ·  up ", pal.label()),
        Span::styled(&s.uptime, Style::default().fg(pal.cyan)),
        Span::styled("  ·  peak CPU ", pal.label()),
        Span::styled(
            format!("{:.0}%", s.peaks.max_cpu_percent),
            Style::default().fg(pal.accent),
        ),
        Span::styled(" RAM ", pal.label()),
        Span::styled(
            format!("{:.0}%", s.peaks.max_mem_percent),
            Style::default().fg(pal.accent),
        ),
        Span::styled(pause, Style::default().fg(pal.yellow).add_modifier(Modifier::BOLD)),
        Span::styled(alert, Style::default().fg(pal.red).add_modifier(Modifier::BOLD)),
        Span::styled(
            format!("  ·  {}", s.profile_name),
            pal.label(),
        ),
    ]);
    f.render_widget(Paragraph::new(line), inner);
}

fn draw_cpu_row(f: &mut Frame, area: Rect, s: &AppState, pal: &Palette) {
    // Más ancho al trend para que no se vea “plano”
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(38),
            Constraint::Percentage(28),
        ])
        .split(area);

    {
        let block = panel(" CPU ", true, pal, s.alerts.cpu);
        let inner = block.inner(cols[0]);
        f.render_widget(block, cols[0]);

        let v = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Min(3),
            ])
            .split(inner);

        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    format!("{:.1}%", s.cpu_global),
                    Style::default()
                        .fg(pal.load_color(s.cpu_global))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  ", pal.label()),
                Span::styled(
                    truncate(&s.cpu_brand, (v[0].width as usize).saturating_sub(12)),
                    pal.label(),
                ),
            ])),
            v[0],
        );

        f.render_widget(
            Gauge::default()
                .gauge_style(pal.gauge_style(s.cpu_global))
                .ratio((s.cpu_global / 100.0).clamp(0.0, 1.0) as f64)
                .label(format!("global {:.1}%", s.cpu_global)),
            v[1],
        );

        f.render_widget(
            Paragraph::new(Span::styled(
                if pal.retro { "CORES" } else { "cores" },
                pal.label(),
            )),
            v[2],
        );

        // Mini bars de núcleos (pixel bars en 8-bit / retro)
        let mut lines: Vec<Line> = Vec::new();
        let per_line = if pal.retro { 2usize } else { 4usize };
        let bar_w = if pal.retro { 6usize } else { 0usize };
        for (row_i, chunk) in s.cpu_cores.chunks(per_line).enumerate() {
            let mut spans = Vec::new();
            for (j, c) in chunk.iter().enumerate() {
                let idx = row_i * per_line + j;
                spans.push(Span::styled(format!("{idx:>2}"), pal.label()));
                if bar_w > 0 {
                    spans.push(Span::styled(
                        format!(" {} ", pal.mini_bar(*c, bar_w)),
                        Style::default().fg(pal.load_color(*c)),
                    ));
                }
                spans.push(Span::styled(
                    format!(" {:>4.0}% ", c),
                    Style::default().fg(pal.load_color(*c)),
                ));
            }
            lines.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(lines), v[3]);
    }

    {
        let last = s.cpu_history.back().copied().unwrap_or(0.0) as f32;
        let block = panel(
            &format!(" CPU TREND  {last:.0}% "),
            last >= 80.0,
            pal,
            last >= 80.0,
        );
        let inner = block.inner(cols[1]);
        f.render_widget(block, cols[1]);
        // Legend de color
        let chart = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(3)])
            .split(inner);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("low ", Style::default().fg(pal.green)),
                Span::styled("mid ", Style::default().fg(pal.yellow)),
                Span::styled("high ", Style::default().fg(pal.red)),
                Span::styled(
                    format!("· peak {:.0}%", s.peaks.max_cpu_percent),
                    pal.label(),
                ),
            ])),
            chart[0],
        );
        draw_colored_history(f, chart[1], &s.cpu_history, pal);
    }

    {
        let block = panel(" MEMORY ", false, pal, s.alerts.mem);
        let inner = block.inner(cols[2]);
        f.render_widget(block, cols[2]);

        let v = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(2),
            ])
            .split(inner);

        let ram_style = pal.critical_value(s.mem_pct, s.thresholds.mem_high);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("RAM ", pal.label()),
                Span::styled(format!("{:.1}%", s.mem_pct), ram_style),
                if s.alerts.mem {
                    Span::styled(" ⚠", Style::default().fg(pal.red).add_modifier(Modifier::BOLD))
                } else {
                    Span::raw("")
                },
            ])),
            v[0],
        );
        f.render_widget(
            Gauge::default()
                .gauge_style(pal.gauge_style(s.mem_pct))
                .ratio((s.mem_pct / 100.0).clamp(0.0, 1.0) as f64)
                .label(Span::styled(s.mem_label(), ram_style)),
            v[1],
        );
        let swap_style = pal.critical_value(s.swap_pct, s.thresholds.mem_high);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("SWAP ", pal.label()),
                Span::styled(format!("{:.1}%", s.swap_pct), swap_style),
            ])),
            v[2],
        );
        f.render_widget(
            Gauge::default()
                .gauge_style(pal.gauge_style(s.swap_pct))
                .ratio((s.swap_pct / 100.0).clamp(0.0, 1.0) as f64)
                .label(Span::styled(s.swap_label(), swap_style)),
            v[3],
        );
        draw_colored_history_1d(f, v[4], &s.mem_history, pal);
    }
}

fn draw_mid_row(f: &mut Frame, area: Rect, s: &AppState, pal: &Palette) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ])
        .split(area);

    {
        let max_disk = s.disks.iter().map(|d| d.pct).fold(0.0_f32, f32::max);
        let sev = disk_severity(max_disk, s.thresholds);
        let title = match sev {
            DiskSeverity::Critical => " DISK ‼ CRITICAL ",
            DiskSeverity::Warn => " DISK ⚠ HIGH ",
            DiskSeverity::Ok => " DISKS / IO ",
        };
        let border = pal.disk_border(
            s.tick,
            sev == DiskSeverity::Critical,
            sev == DiskSeverity::Warn,
        );
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(pal.border_type())
            .border_style(border)
            .title(Span::styled(pal.decorate_title(title), pal.title()))
            .style(Style::default().bg(pal.panel).fg(pal.text));
        let inner = block.inner(cols[0]);
        f.render_widget(block, cols[0]);

        let v = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Min(2),
            ])
            .split(inner);

        let disk_num = pal.critical_value(max_disk, 90.0);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("max ", pal.label()),
                Span::styled(format!("{max_disk:.0}%"), disk_num),
                Span::styled(
                    match sev {
                        DiskSeverity::Critical => "  · CRÍTICO espacio",
                        DiskSeverity::Warn => "  · espacio bajo",
                        DiskSeverity::Ok => "",
                    },
                    Style::default()
                        .fg(if sev == DiskSeverity::Critical {
                            pal.red
                        } else {
                            pal.yellow
                        })
                        .add_modifier(Modifier::BOLD),
                ),
            ])),
            v[0],
        );
        f.render_widget(
            Gauge::default()
                .gauge_style(pal.gauge_style(max_disk))
                .ratio((max_disk / 100.0).clamp(0.0, 1.0) as f64)
                .label(Span::styled(
                    format!("disk fill {max_disk:.1}%"),
                    pal.critical_value(max_disk, 90.0),
                )),
            v[1],
        );
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("IO ", pal.label()),
                Span::styled(
                    format!("R {}/s", rate(s.disk_read_rate)),
                    Style::default().fg(pal.green),
                ),
                Span::styled(
                    format!("  W {}/s", rate(s.disk_write_rate)),
                    Style::default().fg(pal.cyan),
                ),
            ])),
            v[2],
        );

        let mut lines = Vec::new();
        for d in s.disks.iter().take(4) {
            let warn = if d.pct >= s.thresholds.disk_high {
                " ⚠"
            } else {
                ""
            };
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{:<8}", truncate(&d.mount, 8)),
                    pal.value_bold(),
                ),
                Span::styled(
                    format!(" {:>4.0}%{warn} ", d.pct),
                    Style::default().fg(pal.load_color(d.pct)),
                ),
                Span::styled(
                    format!("{} / {}", bytes(d.used), bytes(d.total)),
                    pal.value(),
                ),
            ]));
        }
        f.render_widget(Paragraph::new(lines), v[3]);
    }

    {
        let block = panel(" NETWORK ", false, pal, false);
        let inner = block.inner(cols[1]);
        f.render_widget(block, cols[1]);
        if s.nets.is_empty() {
            f.render_widget(
                Paragraph::new(Span::styled("sin interfaces", pal.label())),
                inner,
            );
        } else {
            let mut lines = Vec::new();
            for n in s.nets.iter().take(5) {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{:<12}", truncate(&n.name, 12)),
                        pal.value_bold(),
                    ),
                    Span::styled(
                        format!(" ↓{}/s", rate(n.rx_rate)),
                        Style::default().fg(pal.green),
                    ),
                    Span::styled(
                        format!(" ↑{}/s", rate(n.tx_rate)),
                        Style::default().fg(pal.cyan),
                    ),
                ]));
            }
            f.render_widget(Paragraph::new(lines), inner);
        }
    }

    {
        let gpu_hot = s.alerts.gpu_temp;
        let block = panel(
            if gpu_hot {
                " GPU ⚠ HOT "
            } else {
                " GPU / SENSORS / BAT "
            },
            gpu_hot,
            pal,
            gpu_hot,
        );
        let inner = block.inner(cols[2]);
        f.render_widget(block, cols[2]);

        let parts = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Min(2),
            ])
            .split(inner);

        let mut lines: Vec<Line> = Vec::new();
        if s.gpu.available() {
            for (i, g) in s.gpu.devices.iter().enumerate().take(1) {
                lines.push(Line::from(Span::styled(
                    format!("GPU{i} {}", truncate(&g.name, 22)),
                    pal.value_bold(),
                )));
                if let Some(u) = g.utilization_percent {
                    lines.push(Line::from(vec![
                        Span::styled("use ", pal.label()),
                        Span::styled(
                            format!("{u:.0}%"),
                            Style::default()
                                .fg(pal.load_color(u))
                                .add_modifier(Modifier::BOLD),
                        ),
                        if let (Some(vu), Some(vt)) = (g.memory_used_mib, g.memory_total_mib) {
                            Span::styled(
                                format!("  vram {vu}/{vt}"),
                                Style::default().fg(pal.cyan),
                            )
                        } else {
                            Span::raw("")
                        },
                    ]));
                }
                if let Some(t) = g.temperature_c {
                    let badge = if t >= 80.0 {
                        "  HOT"
                    } else if t >= 75.0 {
                        "  warm"
                    } else {
                        ""
                    };
                    lines.push(Line::from(vec![
                        Span::styled("temp ", pal.label()),
                        Span::styled(
                            format!("{t:.0}°C{badge}"),
                            Style::default()
                                .fg(pal.temp_color(t))
                                .add_modifier(Modifier::BOLD),
                        ),
                    ]));
                }
            }
        } else {
            lines.push(Line::from(Span::styled(
                truncate(&s.gpu.note, parts[0].width as usize),
                pal.label(),
            )));
        }
        f.render_widget(Paragraph::new(lines), parts[0]);

        // Trends GPU use / VRAM (modelos locales)
        f.render_widget(
            Paragraph::new(Span::styled("gpu use", pal.label())),
            Rect {
                x: parts[1].x,
                y: parts[1].y,
                width: parts[1].width.min(8),
                height: 1,
            },
        );
        let util_area = Rect {
            x: parts[1].x,
            y: parts[1].y.saturating_add(1),
            width: parts[1].width,
            height: 1,
        };
        draw_colored_history_1d(f, util_area, &s.gpu_util_history, pal);

        f.render_widget(
            Paragraph::new(Span::styled("vram", pal.label())),
            Rect {
                x: parts[2].x,
                y: parts[2].y,
                width: parts[2].width.min(8),
                height: 1,
            },
        );
        let vram_area = Rect {
            x: parts[2].x,
            y: parts[2].y.saturating_add(1),
            width: parts[2].width,
            height: 1,
        };
        draw_colored_history_1d(f, vram_area, &s.gpu_vram_history, pal);

        let mut bottom = Vec::new();
        if s.sensors.has_temps() {
            for t in s.sensors.temperatures.iter().take(2) {
                bottom.push(Line::from(Span::styled(
                    format!("{} {:.0}°C", truncate(&t.label, 14), t.celsius),
                    Style::default().fg(pal.temp_color(t.celsius)),
                )));
            }
        }
        if s.battery.available {
            let pct = s.battery.percent.unwrap_or(0.0);
            bottom.push(Line::from(Span::styled(
                format!("bat {pct:.0}% {}", s.battery.state),
                Style::default().fg(pal.cyan),
            )));
        } else if bottom.is_empty() {
            bottom.push(Line::from(Span::styled("bat n/a", pal.label())));
        }
        f.render_widget(Paragraph::new(bottom), parts[3]);
    }
}

fn draw_bottom(f: &mut Frame, area: Rect, s: &AppState, pal: &Palette) {
    let sort_label = match s.sort {
        SortKey::Cpu => "CPU",
        SortKey::Mem => "MEM",
        SortKey::Name => "NAME",
    };
    let filter_note = if s.filter.is_empty() {
        String::new()
    } else {
        format!(" filter=\"{}\"", s.filter)
    };
    let view = prepare_proc_view(&s.procs, &s.filter, s.sort);
    let selected = clamp_scroll(s.selected, view.len());
    let title = format!(
        " PROCESSES  sort={sort_label}{filter_note}  top={}  [{}/{}]  (p/m/n / ↑↓ k) ",
        s.top_n,
        if view.is_empty() { 0 } else { selected + 1 },
        view.len()
    );
    let block = panel(&title, false, pal, false);
    let inner = block.inner(area);
    f.render_widget(block, area);
    // Filas de datos visibles = alto del panel menos la fila de cabecera de la tabla.
    let viewport = (inner.height.saturating_sub(1) as usize).max(1);
    let (start, end) = visible_range(selected, view.len(), viewport);
    let _offset = scroll_offset(selected, view.len(), viewport);

    let header = Row::new(vec!["PID", "CPU%", "MEM", "NAME"])
        .style(
            Style::default()
                .fg(pal.accent)
                .add_modifier(Modifier::BOLD),
        );

    // Solo filas de la ventana visible; la selección se mantiene en viewport vía scroll_offset.
    let rows = view[start..end].iter().enumerate().map(|(i, p)| {
        let abs = start + i;
        let style = if abs == selected {
            Style::default()
                .bg(pal.border)
                .fg(pal.text)
                .add_modifier(Modifier::BOLD)
        } else {
            pal.value()
        };
        Row::new(vec![
            Cell::from(p.pid.clone()),
            Cell::from(format!("{:.1}", p.cpu))
                .style(Style::default().fg(pal.load_color(p.cpu))),
            Cell::from(bytes(p.mem)),
            Cell::from(truncate(&p.name, 40)),
        ])
        .style(style)
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Length(8),
            Constraint::Length(12),
            Constraint::Min(20),
        ],
    )
    .header(header);

    f.render_widget(table, inner);
}

fn draw_footer(
    f: &mut Frame,
    area: Rect,
    s: &AppState,
    pal: &Palette,
    mode: &InputMode,
    status: &str,
) {
    let mode_s = match mode {
        InputMode::Filter => format!("FILTER: {}_", s.filter),
        InputMode::Normal => status.to_string(),
    };
    let quit_label = match s.lang {
        crate::i18n::Lang::En => "quit ",
        crate::i18n::Lang::Es => "salir ",
    };
    let theme_label = match s.lang {
        crate::i18n::Lang::En => format!("theme({}) ", s.theme.name()),
        crate::i18n::Lang::Es => format!("tema({}) ", s.theme.name()),
    };
    let text = Line::from(vec![
        Span::styled(
            " q ",
            Style::default()
                .fg(pal.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(quit_label, pal.label()),
        Span::styled("Space ", Style::default().fg(pal.yellow)),
        Span::styled("pause ", pal.label()),
        Span::styled("p/m/n ", Style::default().fg(pal.cyan)),
        Span::styled("sort ", pal.label()),
        Span::styled("/ ", Style::default().fg(pal.cyan)),
        Span::styled("filter ", pal.label()),
        Span::styled("t ", Style::default().fg(pal.accent)),
        Span::styled(theme_label, pal.label()),
        Span::styled("? ", Style::default().fg(pal.accent)),
        Span::styled("help ", pal.label()),
        Span::styled("k ", Style::default().fg(pal.red)),
        Span::styled("kill  ", pal.label()),
        Span::styled(mode_s, Style::default().fg(pal.green)),
    ]);
    f.render_widget(
        Paragraph::new(text).style(Style::default().bg(pal.bg)),
        area,
    );
}

fn draw_help_overlay(f: &mut Frame, area: Rect, s: &AppState, pal: &Palette) {
    let popup = centered_rect(70, 70, area);
    f.render_widget(Clear, popup);
    let title_text = match s.lang {
        crate::i18n::Lang::En => "HELP",
        crate::i18n::Lang::Es => "AYUDA",
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(pal.border_type())
        .border_style(pal.border_focus())
        .title(Span::styled(pal.decorate_title(title_text), pal.title()))
        .style(Style::default().bg(pal.panel).fg(pal.text));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    f.render_widget(
        Paragraph::new(help_text(s.lang))
            .style(pal.value())
            .wrap(Wrap { trim: false }),
        inner,
    );
}

fn draw_confirm(f: &mut Frame, area: Rect, s: &AppState, pal: &Palette, msg: &str) {
    let popup = centered_rect(50, 20, area);
    f.render_widget(Clear, popup);
    let title_text = match s.lang {
        crate::i18n::Lang::En => "CONFIRM KILL",
        crate::i18n::Lang::Es => "CONFIRMAR MATAR",
    };
    let prompt_footer = match s.lang {
        crate::i18n::Lang::En => "  y = yes   n/Esc = no",
        crate::i18n::Lang::Es => "  y/s = sí   n/Esc = no",
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(pal.border_type())
        .border_style(pal.alert_border())
        .title(Span::styled(pal.decorate_title(title_text), pal.title()))
        .style(Style::default().bg(pal.panel));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    f.render_widget(
        Paragraph::new(format!("{msg}\n\n{prompt_footer}"))
            .style(Style::default().fg(pal.red).add_modifier(Modifier::BOLD)),
        inner,
    );
}

fn panel(title: &str, hot: bool, pal: &Palette, alert: bool) -> Block<'static> {
    let border = if alert {
        pal.alert_border()
    } else if hot {
        pal.border_focus()
    } else {
        pal.border()
    };
    Block::default()
        .borders(Borders::ALL)
        .border_type(pal.border_type())
        .border_style(border)
        .title(Span::styled(pal.decorate_title(title), pal.title()))
        .style(Style::default().bg(pal.panel).fg(pal.text))
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let count = s.chars().count();
    if count <= max {
        s.to_string()
    } else if max <= 1 {
        s.chars().take(max).collect()
    } else {
        let mut t: String = s.chars().take(max - 1).collect();
        t.push('…');
        t
    }
}

fn rate(bps: f64) -> String {
    if bps < 1024.0 {
        format!("{bps:.0} B")
    } else if bps < 1024.0 * 1024.0 {
        format!("{:.1} KiB", bps / 1024.0)
    } else if bps < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.2} MiB", bps / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GiB", bps / (1024.0 * 1024.0 * 1024.0))
    }
}

/// Historial multi-fila con color por nivel de uso (verde→ámbar→rojo).
/// Altura: escala dinámica al pico de la ventana (mín. 25 %) para que no se vea plano en idle/medio.
fn draw_colored_history(
    f: &mut Frame,
    area: Rect,
    history: &std::collections::VecDeque<f64>,
    pal: &Palette,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let h = area.height as usize;
    let samples = resample_history(history, w);
    let peak = samples
        .iter()
        .copied()
        .fold(0.0_f64, f64::max)
        .clamp(25.0, 100.0);
    let mut lines: Vec<Line> = Vec::with_capacity(h);

    for row in 0..h {
        // Fila 0 = arriba
        let level_lo = ((h - 1 - row) as f64 / h as f64) * peak;
        let level_hi = ((h - row) as f64 / h as f64) * peak;
        let mut spans = Vec::with_capacity(w);
        for &v_raw in &samples {
            let v = v_raw.clamp(0.0, 100.0);
            let ch = if v >= level_hi {
                '█'
            } else if v > level_lo {
                let frac = (v - level_lo) / (level_hi - level_lo).max(0.001);
                if frac > 0.66 {
                    '▇'
                } else if frac > 0.33 {
                    '▄'
                } else {
                    '▂'
                }
            } else if row == h - 1 && v > 0.5 {
                '▁' // línea base si hay actividad mínima
            } else {
                ' '
            };
            // Color siempre por valor real 0–100 (no por escala visual)
            spans.push(Span::styled(
                ch.to_string(),
                Style::default().fg(pal.load_color(v as f32)),
            ));
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), area);
}

/// Sparkline de 1 fila con color por columna (GPU use / VRAM).
fn draw_colored_history_1d(
    f: &mut Frame,
    area: Rect,
    history: &std::collections::VecDeque<f64>,
    pal: &Palette,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let samples = resample_history(history, w);
    let mut spans = Vec::with_capacity(w);
    const BLOCKS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    for &v in &samples {
        let v = v.clamp(0.0, 100.0);
        let idx = ((v / 100.0) * (BLOCKS.len() - 1) as f64).round() as usize;
        let idx = idx.min(BLOCKS.len() - 1);
        spans.push(Span::styled(
            BLOCKS[idx].to_string(),
            Style::default().fg(pal.load_color(v as f32)),
        ));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// Re-muestrea el historial a `width` columnas (últimos valores).
fn resample_history(history: &std::collections::VecDeque<f64>, width: usize) -> Vec<f64> {
    if width == 0 {
        return Vec::new();
    }
    if history.is_empty() {
        return vec![0.0; width];
    }
    let n = history.len();
    let mut out = Vec::with_capacity(width);
    for i in 0..width {
        // mapea columna i → índice en history (preferir cola reciente)
        let idx = if width == 1 {
            n - 1
        } else {
            (i * (n - 1)) / (width - 1)
        };
        out.push(history[idx]);
    }
    out
}

#[cfg(test)]
mod history_tests {
    use super::resample_history;
    use std::collections::VecDeque;

    #[test]
    fn resample_empty_and_full() {
        let empty = VecDeque::new();
        assert_eq!(resample_history(&empty, 5), vec![0.0; 5]);
        let mut q = VecDeque::new();
        for i in 0..10 {
            q.push_back(i as f64 * 10.0);
        }
        let r = resample_history(&q, 5);
        assert_eq!(r.len(), 5);
        assert!((r[0] - 0.0).abs() < f64::EPSILON);
        assert!((r[4] - 90.0).abs() < f64::EPSILON);
    }
}
