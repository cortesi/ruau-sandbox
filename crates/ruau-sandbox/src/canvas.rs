//! The `canvas` host module: a typed drawing API that scripts call, and the
//! commands that it records for the UI to paint.

use std::sync::{Arc, Mutex};

use ruau::{
    declaration::DeclarationSource,
    module::{Binding, Builder},
    vm::{
        HostArgCursor, MultiValue, NativeModule, RuntimeError, Scope, ScopedValue, StashedClosure,
        module::ModuleValue,
    },
};

/// Name of the host module, and of its global table.
pub const CANVAS_MODULE: &str = "canvas";

/// Width of the canvas, in canvas units.
pub const CANVAS_WIDTH: f32 = 480.0;

/// Height of the canvas, in canvas units.
pub const CANVAS_HEIGHT: f32 = 360.0;

/// Maximum number of commands that one run records.
pub const MAX_DRAW_COMMANDS: usize = 20_000;

/// Maximum number of points that the commands of one run hold. A command
/// without a list of points counts as one point.
pub const MAX_DRAW_POINTS: usize = 100_000;

/// The declaration of the module. The checker types each call of the module
/// against it.
pub const CANVAS_DECLARATION: &str = r#"declare canvas: {
    --- Width of the canvas, in canvas units.
    width: number,
    --- Height of the canvas, in canvas units.
    height: number,

    --- Fills the canvas with `color`, and discards earlier drawing.
    clear: (color: string?) -> (),

    --- Draws a line from (`x1`, `y1`) to (`x2`, `y2`).
    line: (
        x1: number, y1: number, x2: number, y2: number,
        color: string?, width: number?
    ) -> (),

    --- Fills the rectangle with the top left corner (`x`, `y`).
    rect: (
        x: number, y: number, width: number, height: number,
        color: string?
    ) -> (),

    --- Fills the circle with the center (`x`, `y`).
    circle: (x: number, y: number, radius: number, color: string?) -> (),

    --- Draws the outline of the circle with the center (`x`, `y`).
    ring: (
        x: number, y: number, radius: number,
        color: string?, width: number?
    ) -> (),

    --- Draws lines from point to point. `points` holds the x and the y
    --- of each point in turn: { x1, y1, x2, y2, ... }.
    polyline: (points: { number }, color: string?, width: number?) -> (),

    --- Fills the convex polygon with the corners `points`, which holds
    --- the x and the y of each corner in turn.
    polygon: (points: { number }, color: string?) -> (),

    --- Draws `text` with its top left corner at (`x`, `y`).
    text: (
        x: number, y: number, text: string,
        color: string?, size: number?
    ) -> (),

    --- Returns a color for a hue in degrees, and a saturation, a
    --- lightness, and an opacity from 0 to 1. A color is `#rrggbb`,
    --- `#rrggbbaa`, or a name such as `red`.
    hsl: (
        hue: number, saturation: number, lightness: number,
        alpha: number?
    ) -> string,

    --- Animates the canvas: the host calls `frame` before each repaint,
    --- with the seconds since the animation began and since the frame
    --- before. Each call spends gas from the budget of the run, and the
    --- animation stops when the budget is spent.
    animate: (frame: (time: number, delta: number) -> ()) -> (),
}
"#;

/// Color of a drawing command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Opacity.
    pub a: u8,
}

impl Color {
    /// The color of a command that names none.
    pub const DEFAULT: Self = Self::rgb(0xea, 0xed, 0xf3);

    /// The color of a canvas that a script has not cleared.
    pub const BACKGROUND: Self = Self::rgb(0x0c, 0x0e, 0x14);

    /// An opaque color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 0xff }
    }

    /// Parses `#rgb`, `#rrggbb`, `#rrggbbaa`, or one of the named colors.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if let Some(hex) = text.strip_prefix('#') {
            return Self::parse_hex(hex);
        }
        let (r, g, b) = match text.to_ascii_lowercase().as_str() {
            "black" => (0x00, 0x00, 0x00),
            "white" => (0xff, 0xff, 0xff),
            "gray" | "grey" => (0x8a, 0x93, 0xa5),
            "red" => (0xff, 0x7a, 0x7a),
            "orange" => (0xf7, 0xa8, 0x5b),
            "yellow" => (0xf2, 0xc4, 0x66),
            "green" => (0x6d, 0xdb, 0x8b),
            "cyan" => (0x67, 0xd8, 0xef),
            "blue" => (0x82, 0xaa, 0xff),
            "purple" => (0xc7, 0x92, 0xea),
            "pink" => (0xf4, 0x8f, 0xc6),
            _ => return None,
        };
        Some(Self::rgb(r, g, b))
    }

    /// Parses the digits of a hexadecimal color.
    fn parse_hex(hex: &str) -> Option<Self> {
        if !hex.is_ascii() {
            return None;
        }
        let channel = |index: usize| u8::from_str_radix(hex.get(index..index + 2)?, 16).ok();
        let nibble = |index: usize| {
            let value = u8::from_str_radix(hex.get(index..=index)?, 16).ok()?;
            Some(value * 0x11)
        };
        match hex.len() {
            3 => Some(Self::rgb(nibble(0)?, nibble(1)?, nibble(2)?)),
            6 => Some(Self::rgb(channel(0)?, channel(2)?, channel(4)?)),
            8 => Some(Self {
                r: channel(0)?,
                g: channel(2)?,
                b: channel(4)?,
                a: channel(6)?,
            }),
            _ => None,
        }
    }

    /// The color for a hue in degrees, and a saturation and a lightness from
    /// 0 to 1. Values outside the range are wrapped or clamped.
    #[must_use]
    pub fn from_hsl(hue: f64, saturation: f64, lightness: f64) -> Self {
        let hue = if hue.is_finite() {
            hue.rem_euclid(360.0) / 60.0
        } else {
            0.0
        };
        let saturation = clamp_unit(saturation);
        let lightness = clamp_unit(lightness);
        let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
        let second = chroma * (1.0 - (hue.rem_euclid(2.0) - 1.0).abs());
        let (r, g, b) = match hue as u8 {
            0 => (chroma, second, 0.0),
            1 => (second, chroma, 0.0),
            2 => (0.0, chroma, second),
            3 => (0.0, second, chroma),
            4 => (second, 0.0, chroma),
            _ => (chroma, 0.0, second),
        };
        let offset = lightness - chroma / 2.0;
        let channel = |value: f64| ((value + offset) * 255.0).round().clamp(0.0, 255.0) as u8;
        Self::rgb(channel(r), channel(g), channel(b))
    }

    /// The `#rrggbb` or `#rrggbbaa` form of this color.
    #[must_use]
    pub fn hex(self) -> String {
        if self.a == 0xff {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

/// Clamps `value` to the range from 0 to 1. A value that is not a number is
/// 0.
fn clamp_unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// One drawing command that a script issued, in canvas units.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    /// Fill the canvas.
    Clear {
        /// Fill color.
        color: Color,
    },
    /// Draw a line.
    Line {
        /// Start point.
        from: [f32; 2],
        /// End point.
        to: [f32; 2],
        /// Stroke color.
        color: Color,
        /// Stroke width.
        width: f32,
    },
    /// Fill a rectangle.
    Rect {
        /// Top left corner.
        min: [f32; 2],
        /// Width and height.
        size: [f32; 2],
        /// Fill color.
        color: Color,
    },
    /// Fill a circle.
    Circle {
        /// Center point.
        center: [f32; 2],
        /// Radius.
        radius: f32,
        /// Fill color.
        color: Color,
    },
    /// Draw the outline of a circle.
    Ring {
        /// Center point.
        center: [f32; 2],
        /// Radius.
        radius: f32,
        /// Stroke color.
        color: Color,
        /// Stroke width.
        width: f32,
    },
    /// Draw lines from point to point.
    Polyline {
        /// The points, in order.
        points: Vec<[f32; 2]>,
        /// Stroke color.
        color: Color,
        /// Stroke width.
        width: f32,
    },
    /// Fill a convex polygon.
    Polygon {
        /// The corners, in order.
        points: Vec<[f32; 2]>,
        /// Fill color.
        color: Color,
    },
    /// Draw text.
    Text {
        /// Top left corner.
        position: [f32; 2],
        /// Text to draw.
        text: String,
        /// Text color.
        color: Color,
        /// Font size.
        size: f32,
    },
}

impl DrawCommand {
    /// The number of points that this command holds, for the limit on the
    /// points of a run.
    fn points(&self) -> usize {
        match self {
            Self::Polyline { points, .. } | Self::Polygon { points, .. } => points.len(),
            _ => 1,
        }
    }
}

/// The commands of one run, shared between the host module and its caller.
#[derive(Debug, Clone, Default)]
pub struct CanvasLog(Arc<Mutex<Vec<DrawCommand>>>);

impl CanvasLog {
    /// Records `command`. A `Clear` discards the commands before it.
    fn push(&self, command: DrawCommand) -> Result<(), RuntimeError> {
        let mut commands = self
            .0
            .lock()
            .map_err(|_| RuntimeError::runtime("canvas is not available"))?;
        if matches!(command, DrawCommand::Clear { .. }) {
            commands.clear();
        }
        if commands.len() >= MAX_DRAW_COMMANDS {
            return Err(RuntimeError::runtime(format!(
                "canvas holds at most {MAX_DRAW_COMMANDS} drawing commands"
            )));
        }
        let points = commands.iter().map(DrawCommand::points).sum::<usize>();
        if points + command.points() > MAX_DRAW_POINTS {
            return Err(RuntimeError::runtime(format!(
                "canvas holds at most {MAX_DRAW_POINTS} points"
            )));
        }
        commands.push(command);
        Ok(())
    }

    /// The recorded commands. The log keeps them: a frame of an animation
    /// draws over the frames before it, until it clears the canvas.
    pub fn snapshot(&self) -> Vec<DrawCommand> {
        self.0
            .lock()
            .map(|commands| commands.clone())
            .unwrap_or_default()
    }
}

/// The function that a script gave to `canvas.animate`, shared between the
/// host module and its caller.
#[derive(Debug, Clone, Default)]
pub struct FrameSlot(Arc<Mutex<Option<StashedClosure>>>);

impl FrameSlot {
    /// Sets the function that the host calls for each frame.
    fn set(&self, frame: StashedClosure) -> Result<(), RuntimeError> {
        *self
            .0
            .lock()
            .map_err(|_| RuntimeError::runtime("canvas is not available"))? = Some(frame);
        Ok(())
    }

    /// Takes the function that the script set, if it set one.
    pub fn take(&self) -> Option<StashedClosure> {
        self.0.lock().ok().and_then(|mut frame| frame.take())
    }
}

/// Builds the `canvas` host module, which records its commands in `log` and
/// the function of an animation in `frame`.
pub fn native_module(log: &CanvasLog, frame: &FrameSlot) -> Arc<dyn NativeModule> {
    let mut builder =
        Builder::from_declaration(CANVAS_MODULE, DeclarationSource::Text(CANVAS_DECLARATION));
    let binding = || Binding::declared_library(CANVAS_MODULE);
    builder.constant(
        "width",
        binding(),
        ModuleValue::from(f64::from(CANVAS_WIDTH)),
    );
    builder.constant(
        "height",
        binding(),
        ModuleValue::from(f64::from(CANVAS_HEIGHT)),
    );

    let commands = log.clone();
    builder.cursor_function("clear", binding(), move |mut args| {
        let color = color_argument(&mut args, Color::BACKGROUND)?;
        args.finish()?;
        commands.push(DrawCommand::Clear { color })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("line", binding(), move |mut args| {
        let from = point_arguments(&mut args, "x1", "y1")?;
        let to = point_arguments(&mut args, "x2", "y2")?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        let width = size_argument(&mut args, "width", 1.5)?;
        args.finish()?;
        commands.push(DrawCommand::Line {
            from,
            to,
            color,
            width,
        })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("rect", binding(), move |mut args| {
        let min = point_arguments(&mut args, "x", "y")?;
        let size = point_arguments(&mut args, "width", "height")?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        args.finish()?;
        commands.push(DrawCommand::Rect { min, size, color })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("circle", binding(), move |mut args| {
        let center = point_arguments(&mut args, "x", "y")?;
        let radius = number_argument(&mut args, "radius")?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        args.finish()?;
        commands.push(DrawCommand::Circle {
            center,
            radius,
            color,
        })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("ring", binding(), move |mut args| {
        let center = point_arguments(&mut args, "x", "y")?;
        let radius = number_argument(&mut args, "radius")?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        let width = size_argument(&mut args, "width", 1.5)?;
        args.finish()?;
        commands.push(DrawCommand::Ring {
            center,
            radius,
            color,
            width,
        })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("polyline", binding(), move |mut args| {
        let points = points_argument(&mut args, 2)?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        let width = size_argument(&mut args, "width", 1.5)?;
        args.finish()?;
        commands.push(DrawCommand::Polyline {
            points,
            color,
            width,
        })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("polygon", binding(), move |mut args| {
        let points = points_argument(&mut args, 3)?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        args.finish()?;
        commands.push(DrawCommand::Polygon { points, color })?;
        Ok(MultiValue::new())
    });

    let commands = log.clone();
    builder.cursor_function("text", binding(), move |mut args| {
        let position = point_arguments(&mut args, "x", "y")?;
        let text: String = args.required("text")?;
        let color = color_argument(&mut args, Color::DEFAULT)?;
        let size = size_argument(&mut args, "size", 14.0)?;
        args.finish()?;
        commands.push(DrawCommand::Text {
            position,
            text,
            color,
            size,
        })?;
        Ok(MultiValue::new())
    });

    builder.scoped_function_fn(
        "hsl",
        binding(),
        |_scope: &Scope<'_>,
         (hue, saturation, lightness, alpha): (f64, f64, f64, Option<f64>)|
         -> Result<String, RuntimeError> {
            let mut color = Color::from_hsl(hue, saturation, lightness);
            if let Some(alpha) = alpha {
                color.a = (clamp_unit(alpha) * 255.0).round() as u8;
            }
            Ok(color.hex())
        },
    );

    // The function outlives this call: the host keeps it, and calls it for
    // each frame after the script returns.
    let frame = frame.clone();
    builder.borrowed_function("animate", binding(), move |scope, args| {
        let mut args = args.iter();
        let (Some(ScopedValue::Function(function)), None) = (args.next(), args.next()) else {
            return Err(RuntimeError::runtime(
                "canvas.animate takes one argument, a function",
            ));
        };
        frame.set(scope.stash_function(function)?)?;
        Ok(MultiValue::new())
    });

    builder
        .build()
        .expect("the canvas declaration matches its bindings")
}

/// Decodes one required number, as a canvas coordinate.
fn number_argument(args: &mut HostArgCursor<'_, '_>, name: &str) -> Result<f32, RuntimeError> {
    let value: f64 = args.required(name)?;
    if value.is_finite() {
        Ok(value as f32)
    } else {
        Err(RuntimeError::runtime(format!(
            "canvas argument '{name}' is not a finite number"
        )))
    }
}

/// Decodes a required list of the x and the y of each point in turn, with
/// at least `least` points.
fn points_argument(
    args: &mut HostArgCursor<'_, '_>,
    least: usize,
) -> Result<Vec<[f32; 2]>, RuntimeError> {
    let numbers: Vec<f64> = args.required("points")?;
    if numbers.len() % 2 != 0 || numbers.len() / 2 < least {
        return Err(RuntimeError::runtime(format!(
            "canvas argument 'points' holds an x and a y for each of at least {least} points"
        )));
    }
    if numbers.iter().any(|number| !number.is_finite()) {
        return Err(RuntimeError::runtime(
            "canvas argument 'points' holds a number that is not finite",
        ));
    }
    Ok(numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[x, y]| [*x as f32, *y as f32])
        .collect())
}

/// Decodes two required numbers, as a point or a size.
fn point_arguments(
    args: &mut HostArgCursor<'_, '_>,
    first: &str,
    second: &str,
) -> Result<[f32; 2], RuntimeError> {
    Ok([
        number_argument(args, first)?,
        number_argument(args, second)?,
    ])
}

/// Decodes one optional positive size, with `default` for an absent one.
fn size_argument(
    args: &mut HostArgCursor<'_, '_>,
    name: &str,
    default: f32,
) -> Result<f32, RuntimeError> {
    let value: Option<f64> = args.optional(name)?;
    match value {
        None => Ok(default),
        Some(value) if value.is_finite() && value > 0.0 => Ok(value as f32),
        Some(_) => Err(RuntimeError::runtime(format!(
            "canvas argument '{name}' is not a positive number"
        ))),
    }
}

/// Decodes one optional color, with `default` for an absent one.
fn color_argument(args: &mut HostArgCursor<'_, '_>, default: Color) -> Result<Color, RuntimeError> {
    let name: Option<String> = args.optional("color")?;
    match name {
        None => Ok(default),
        Some(name) => Color::parse(&name).ok_or_else(|| {
            RuntimeError::runtime(format!(
                "canvas color '{name}' is not a color name or a '#rrggbb' value"
            ))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn colors_parse_hex_and_names() {
        assert_eq!(Color::parse("#fff"), Some(Color::rgb(255, 255, 255)));
        assert_eq!(Color::parse("#102030"), Some(Color::rgb(16, 32, 48)));
        assert_eq!(
            Color::parse("#10203040"),
            Some(Color {
                r: 16,
                g: 32,
                b: 48,
                a: 64
            })
        );
        assert_eq!(Color::parse("Black"), Some(Color::rgb(0, 0, 0)));
        assert_eq!(Color::parse("#12"), None);
        assert_eq!(Color::parse("#ggg"), None);
        assert_eq!(Color::parse("mauve"), None);
    }

    #[test]
    fn hsl_gives_the_primary_colors() {
        assert_eq!(Color::from_hsl(0.0, 1.0, 0.5), Color::rgb(255, 0, 0));
        assert_eq!(Color::from_hsl(120.0, 1.0, 0.5), Color::rgb(0, 255, 0));
        assert_eq!(Color::from_hsl(240.0, 1.0, 0.5), Color::rgb(0, 0, 255));
        assert_eq!(Color::from_hsl(480.0, 1.0, 0.5), Color::rgb(0, 255, 0));
        assert_eq!(Color::from_hsl(0.0, 0.0, 1.0).hex(), "#ffffff");
    }
}
