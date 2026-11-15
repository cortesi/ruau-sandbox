--!strict
-- Colors shared by the modules of the example.

export type Swatch = { fill: string, label: string }

local palette = {
    background = "#0c0e14",
    disc = "#151a24",
    muted = "#5c6475",
}

-- Colors for the polygon with `sides` corners. The hue turns with
-- each side.
function palette.swatch(sides: number): Swatch
    return {
        fill = canvas.hsl(170 + 30 * sides, 0.55, 0.62),
        label = canvas.hsl(170 + 30 * sides, 0.35, 0.75),
    }
end

return palette
