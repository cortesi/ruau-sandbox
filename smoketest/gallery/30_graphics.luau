--!strict

-- Graphics examples on the canvas. An animation starts paused under
-- automation, so each animated page steps a fixed number of frames.
local gallery = require("edev/gallery")

-- A fixture param that hides the wall-clock times of the check and of a run,
-- so that each capture shows the same text.
local TIMELESS = { times = false }

-- Steps a paused animation `frames` frames.
local function step(frames: number)
    eguidev.widget("action.play"):expect({ label = "Resume" })
    local button = eguidev.widget("animation.step")
    for _ = 1, frames do
        button:click()
    end
end

return gallery.pages({
    {
        id = "fractal-tree",
        group = "Graphics",
        title = "Fractal tree",
        caption = "A recursive tree drawn in one run.",
        tags = { "canvas" },
        fixture = "example.fractal-tree",
        params = TIMELESS,
        marker = "output.canvas",
        check = function()
            eguidev.widget("output.status"):expect({ value = "Finished" })
        end,
    },
    {
        id = "torus",
        group = "Graphics",
        title = "Torus",
        caption = "A shaded torus, half a second into its turn.",
        tags = { "canvas", "animation" },
        fixture = "example.torus",
        params = TIMELESS,
        prepare = function()
            step(30)
        end,
        marker = "output.canvas",
    },
    {
        id = "mandelbrot",
        group = "Graphics",
        title = "Mandelbrot",
        caption = "The Mandelbrot set after the 120 frames that draw its rows.",
        tags = { "canvas", "animation" },
        fixture = "example.mandelbrot",
        params = TIMELESS,
        prepare = function()
            step(120)
        end,
        marker = "output.canvas",
    },
})
