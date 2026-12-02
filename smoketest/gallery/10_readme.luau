--!strict

-- The screenshot at the top of the README: the welcome example two seconds
-- into its animation, paused, with the type that the checker inferred for
-- `sunflower` in a hover. The run exports it to
-- `docs/images/readme-screenshot-img_0.png`, which the README of Ruau also
-- shows. The hover leaves the pointer in place, so this page has a script of
-- its own.
local gallery = require("edev/gallery")

-- A fixture param that hides the wall-clock times of the check and of a run,
-- so that each capture shows the same text.
local TIMELESS = { times = false }

-- Frames of the animation before the capture: two seconds at 60 frames each
-- second.
local FRAMES = 120

-- The text of column 1 starts this far from the left edge of `editor.source`,
-- past the gutter, and `TOP` below its top, in logical pixels, as in the type
-- hover smoketest.
local LEFT = 42.4
local TOP = 6

-- Hovers the middle of the first `name` of `line`.
local function hover_name(line: number, name: string)
    local editor = eguidev.widget("editor.source")
    local state = editor:state()
    assert(state ~= nil)
    local measure = editor:text_measure()
    local row = measure.lines[line]
    local column = string.find(row.text, name, 1, true)
    assert(column ~= nil, "line " .. tostring(line) .. " should hold " .. name)
    local char_width = row.width / (utf8.len(row.text) or string.len(row.text))
    local x = state.rect.min.x + LEFT + (column - 1 + string.len(name) / 2) * char_width
    local y = state.rect.min.y + TOP + (line - 0.5) * measure.line_height
    local area = state.interact_rect
    editor:hover({
        position = {
            x = (x - area.min.x) / (area.max.x - area.min.x),
            y = (y - area.min.y) / (area.max.y - area.min.y),
        },
        duration_ms = 100,
    })
end

return gallery.pages({
    {
        id = "readme",
        group = "Editor",
        title = "Welcome example",
        caption = "The welcome example two seconds into its animation, with the inferred type of `sunflower` in a hover.",
        tags = { "readme", "hover", "canvas" },
        fixture = "sandbox.default",
        params = TIMELESS,
        sizes = { "wide" },
        prepare = function()
            eguidev.widget("output.text"):expect({ value_text_contains = "drew 700 seeds" })
            eguidev.widget("action.play"):expect({ label = "Resume" })
            local step = eguidev.widget("animation.step")
            for _ = 1, FRAMES do
                step:click()
            end
            -- egui shows no tooltip while the last click is less than 0.1
            -- seconds older than the last pointer move. A first hover holds
            -- the pointer elsewhere in the editor, so that the move to the
            -- name comes later than that.
            eguidev.widget("editor.source"):hover({ duration_ms = 150 })
            -- `local seeds = sunflower(700, 6.2)` is line 30 of the welcome
            -- example.
            hover_name(30, "sunflower")
        end,
        marker = "editor.hover",
        check = function()
            eguidev.widget("editor.hover"):expect({ value_text_contains = "-> {Seed}" })
            eguidev.widget("status.check_time"):expect({ present = false })
            -- egui shows the tooltip once the pointer has rested for its delay.
            eguidev.widget("editor.tooltip"):wait({ visible = true })
        end,
    },
})
