--!strict
-- Colors shared by the modules of the example.

export type Swatch = { line: string, fill: string, label: string }

local palette = {
    background = "#0c0e14",
    circle = "#2a3142",
    muted = "#5c6475",
}

-- Colors for the polygon with `sides` corners. The hue turns with
-- each side.
function palette.swatch(sides: number): Swatch
    local hue = 170 + 30 * sides
    return {
        line = canvas.hsl(hue, 0.55, 0.62),
        fill = canvas.hsl(hue, 0.55, 0.62, 0.2),
        label = canvas.hsl(hue, 0.35, 0.75),
    }
end

return palette
