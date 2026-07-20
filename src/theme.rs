//! Temas visuales con identidad fuerte (colores + bordes + marca).
use crate::logic::ThemeId;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::BorderType;

/// Set de bordes (ratatui BorderSet).
#[derive(Debug, Clone, Copy)]
pub enum FrameStyle {
    Rounded,
    Plain,
    Double,
    Thick,
    Quadrant,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub border: Color,
    pub border_hot: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub cyan: Color,
    pub green: Color,
    pub yellow: Color,
    pub red: Color,
    pub frame: FrameStyle,
    /// Prefijo/sufijo de títulos de panel, p.ej. "░░ " o "[ ".
    pub title_left: &'static str,
    pub title_right: &'static str,
    /// Marca corta en header / splash.
    pub brand: &'static str,
    /// Tagline del splash.
    pub tagline: &'static str,
    /// Si true, títulos en MAYÚSCULAS y vibe retro.
    pub retro: bool,
    /// Carácter “lleno” para gauges en modo ascii-ish (informativo).
    pub bar_full: char,
    pub bar_empty: char,
}

impl Palette {
    pub fn for_theme(id: ThemeId) -> Self {
        match id {
            ThemeId::Inti => Self {
                bg: Color::Rgb(12, 14, 18),
                panel: Color::Rgb(18, 22, 28),
                border: Color::Rgb(42, 48, 58),
                border_hot: Color::Rgb(232, 168, 56),
                text: Color::Rgb(220, 225, 232),
                muted: Color::Rgb(120, 130, 145),
                accent: Color::Rgb(255, 184, 48),
                cyan: Color::Rgb(64, 196, 210),
                green: Color::Rgb(80, 200, 120),
                yellow: Color::Rgb(240, 190, 60),
                red: Color::Rgb(240, 90, 90),
                frame: FrameStyle::Rounded,
                title_left: "☀ ",
                title_right: " ",
                brand: "INTISTATS",
                tagline: "Hijos del Sol · system vitals",
                retro: false,
                bar_full: '█',
                bar_empty: '░',
            },
            ThemeId::Matrix => Self {
                bg: Color::Rgb(2, 8, 4),
                panel: Color::Rgb(4, 16, 8),
                border: Color::Rgb(0, 80, 30),
                border_hot: Color::Rgb(0, 255, 70),
                text: Color::Rgb(160, 255, 170),
                muted: Color::Rgb(40, 100, 55),
                accent: Color::Rgb(0, 255, 90),
                cyan: Color::Rgb(60, 220, 140),
                green: Color::Rgb(0, 230, 80),
                yellow: Color::Rgb(180, 255, 60),
                red: Color::Rgb(255, 60, 60),
                frame: FrameStyle::Plain,
                title_left: "› ",
                title_right: " ‹",
                brand: "INTI::MATRIX",
                tagline: "wake up, neo — follow the white rabbit",
                retro: false,
                bar_full: '█',
                bar_empty: '▒',
            },
            ThemeId::Ice => Self {
                bg: Color::Rgb(8, 12, 20),
                panel: Color::Rgb(14, 20, 32),
                border: Color::Rgb(50, 70, 110),
                border_hot: Color::Rgb(140, 200, 255),
                text: Color::Rgb(230, 238, 250),
                muted: Color::Rgb(110, 130, 160),
                accent: Color::Rgb(130, 200, 255),
                cyan: Color::Rgb(90, 230, 255),
                green: Color::Rgb(120, 220, 190),
                yellow: Color::Rgb(255, 220, 140),
                red: Color::Rgb(255, 120, 150),
                frame: FrameStyle::Thick,
                title_left: "❄ ",
                title_right: " ",
                brand: "INTISTATS · ICE",
                tagline: "cold metrics · clear signal",
                retro: false,
                bar_full: '█',
                bar_empty: '░',
            },
            ThemeId::EightBit => Self {
                // NES-ish: negro + primarios vivos
                bg: Color::Rgb(0, 0, 0),
                panel: Color::Rgb(16, 16, 32),
                border: Color::Rgb(252, 252, 252),
                border_hot: Color::Rgb(248, 56, 0), // rojo NES
                text: Color::Rgb(252, 252, 252),
                muted: Color::Rgb(116, 116, 116),
                accent: Color::Rgb(248, 56, 0),
                cyan: Color::Rgb(0, 168, 252), // azul NES
                green: Color::Rgb(0, 184, 0),
                yellow: Color::Rgb(248, 216, 0),
                red: Color::Rgb(248, 56, 0),
                frame: FrameStyle::Double,
                title_left: "[ ",
                title_right: " ]",
                brand: "INTI-8BIT",
                tagline: "PRESS START · 1P STATS · HI-SCORE",
                retro: true,
                bar_full: '█',
                bar_empty: '·',
            },
            ThemeId::Neon => Self {
                bg: Color::Rgb(12, 6, 20),
                panel: Color::Rgb(22, 10, 36),
                border: Color::Rgb(80, 20, 120),
                border_hot: Color::Rgb(255, 0, 200),
                text: Color::Rgb(245, 230, 255),
                muted: Color::Rgb(140, 100, 170),
                accent: Color::Rgb(255, 40, 200),
                cyan: Color::Rgb(0, 240, 255),
                green: Color::Rgb(80, 255, 180),
                yellow: Color::Rgb(255, 220, 40),
                red: Color::Rgb(255, 60, 100),
                frame: FrameStyle::Rounded,
                title_left: "◆ ",
                title_right: " ◆",
                brand: "INTI NEON",
                tagline: "synthwave nights · hot metrics",
                retro: false,
                bar_full: '█',
                bar_empty: '░',
            },
            ThemeId::Ember => Self {
                bg: Color::Rgb(14, 8, 6),
                panel: Color::Rgb(28, 14, 10),
                border: Color::Rgb(90, 40, 20),
                border_hot: Color::Rgb(255, 120, 40),
                text: Color::Rgb(255, 230, 210),
                muted: Color::Rgb(150, 100, 80),
                accent: Color::Rgb(255, 140, 50),
                cyan: Color::Rgb(255, 180, 100),
                green: Color::Rgb(200, 160, 60),
                yellow: Color::Rgb(255, 200, 60),
                red: Color::Rgb(255, 70, 40),
                frame: FrameStyle::Thick,
                title_left: "🔥 ",
                title_right: " ",
                brand: "INTI EMBER",
                tagline: "forge hot · stay cool",
                retro: false,
                bar_full: '█',
                bar_empty: '▒',
            },
            ThemeId::HighContrast => Self {
                bg: Color::Black,
                panel: Color::Rgb(0, 0, 0),
                border: Color::White,
                border_hot: Color::Yellow,
                text: Color::White,
                muted: Color::Gray,
                accent: Color::Yellow,
                cyan: Color::Cyan,
                green: Color::Green,
                yellow: Color::Yellow,
                red: Color::Red,
                frame: FrameStyle::Quadrant,
                title_left: "|| ",
                title_right: " ||",
                brand: "INTISTATS HC",
                tagline: "max contrast · a11y first",
                retro: false,
                bar_full: '#',
                bar_empty: '-',
            },
        }
    }

    pub fn border_type(self) -> BorderType {
        match self.frame {
            FrameStyle::Rounded => BorderType::Rounded,
            FrameStyle::Plain => BorderType::Plain,
            FrameStyle::Double => BorderType::Double,
            FrameStyle::Thick => BorderType::Thick,
            FrameStyle::Quadrant => BorderType::QuadrantOutside,
        }
    }

    pub fn decorate_title(self, raw: &str) -> String {
        let body = if self.retro {
            raw.trim().to_ascii_uppercase()
        } else {
            raw.trim().to_string()
        };
        format!("{}{}{}", self.title_left, body, self.title_right)
    }

    pub fn title(self) -> Style {
        let mut s = Style::default().fg(self.accent);
        if self.retro {
            s = s.add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
        } else {
            s = s.add_modifier(Modifier::BOLD);
        }
        s
    }

    pub fn border(self) -> Style {
        Style::default().fg(self.border)
    }

    pub fn border_focus(self) -> Style {
        Style::default()
            .fg(self.border_hot)
            .add_modifier(Modifier::BOLD)
    }

    pub fn label(self) -> Style {
        Style::default().fg(self.muted)
    }

    pub fn value(self) -> Style {
        Style::default().fg(self.text)
    }

    pub fn value_bold(self) -> Style {
        Style::default()
            .fg(self.text)
            .add_modifier(Modifier::BOLD)
    }

    pub fn load_color(self, pct: f32) -> Color {
        if pct < 50.0 {
            self.green
        } else if pct < 80.0 {
            self.yellow
        } else {
            self.red
        }
    }

    pub fn gauge_style(self, pct: f32) -> Style {
        Style::default().fg(self.load_color(pct)).bg(self.panel)
    }

    pub fn temp_color(self, c: f32) -> Color {
        // Alineado con feedback: naranja ~75–80, rojo ≥80
        if c < 75.0 {
            self.green
        } else if c < 80.0 {
            self.yellow
        } else {
            self.red
        }
    }

    pub fn alert_border(self) -> Style {
        Style::default()
            .fg(self.red)
            .add_modifier(Modifier::BOLD | Modifier::RAPID_BLINK)
    }

    /// Borde de disco: parpadeo por tick en crítico (≥90 %), rojo fijo en warn.
    pub fn disk_border(self, tick: u64, critical: bool, warn: bool) -> Style {
        if critical {
            if tick % 2 == 0 {
                Style::default()
                    .fg(self.red)
                    .add_modifier(Modifier::BOLD | Modifier::RAPID_BLINK)
            } else {
                Style::default()
                    .fg(Color::Rgb(180, 40, 40))
                    .add_modifier(Modifier::BOLD)
            }
        } else if warn {
            Style::default()
                .fg(self.yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            self.border()
        }
    }

    /// Estilo de número RAM/SWAP según criticidad.
    pub fn critical_value(self, pct: f32, high: f32) -> Style {
        if pct >= high {
            Style::default()
                .fg(self.red)
                .add_modifier(Modifier::BOLD)
        } else if pct >= high - 10.0 {
            Style::default()
                .fg(self.yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            self.value_bold()
        }
    }

    /// Mini barra de progreso con el charset del tema (para cores 8-bit, etc.).
    pub fn mini_bar(self, pct: f32, width: usize) -> String {
        let width = width.max(1);
        let filled = ((pct.clamp(0.0, 100.0) / 100.0) * width as f32).round() as usize;
        let filled = filled.min(width);
        format!(
            "{}{}",
            self.bar_full.to_string().repeat(filled),
            self.bar_empty.to_string().repeat(width - filled)
        )
    }

    pub fn splash_art(self) -> &'static str {
        match self.brand {
            s if s.contains("8BIT") => {
                "\n\
  ████ █  █ ████ █\n\
   █   ██ █  █   █\n\
   █   █ ██  █   █\n\
  ████ █  █ ████ ████\n\
\n\
   8-BIT SYSTEM MONITOR\n"
            }
            s if s.contains("MATRIX") => {
                "\n\
   01001001 01001110 01010100 01001001\n\
   following the green path…\n"
            }
            s if s.contains("NEON") => {
                "\n\
   ▓▓▓ INTI NEON ▓▓▓\n\
   ─── night drive metrics ───\n"
            }
            s if s.contains("EMBER") => {
                "\n\
   ≈≈≈≈≈≈≈≈≈≈≈≈≈≈\n\
   ≈  EMBER CORE  ≈\n\
   ≈≈≈≈≈≈≈≈≈≈≈≈≈≈\n"
            }
            _ => {
                "\n\
          ☀  INTISTATS\n\
       Hijos del Sol\n"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::ThemeId;

    #[test]
    fn every_theme_has_palette() {
        for id in ThemeId::ALL {
            let p = Palette::for_theme(id);
            assert!(!p.brand.is_empty());
            let t = p.decorate_title("cpu");
            assert!(t.contains("CPU") || t.contains("cpu") || t.contains("Cpu"));
        }
    }

    #[test]
    fn eight_bit_is_retro_uppercase() {
        let p = Palette::for_theme(ThemeId::EightBit);
        assert!(p.retro);
        assert_eq!(p.decorate_title(" cpu "), "[ CPU ]");
        assert!(p.mini_bar(50.0, 4).chars().count() == 4);
    }

    #[test]
    fn themes_use_distinct_frames() {
        use std::collections::HashSet;
        let set: HashSet<u8> = ThemeId::ALL
            .iter()
            .map(|id| match Palette::for_theme(*id).frame {
                FrameStyle::Rounded => 0,
                FrameStyle::Plain => 1,
                FrameStyle::Double => 2,
                FrameStyle::Thick => 3,
                FrameStyle::Quadrant => 4,
            })
            .collect();
        assert!(set.len() >= 3);
    }
}
