-- The screenshot of the README: the welcome example two seconds into its
-- animation, paused, with the type that the checker inferred for
-- `sunflower` in a hover. Each run shows the same frame of the animation.
--
--     edev eval --out-dir docs/images scripts/readme-screenshot.luau

-- Frames of the animation before the screenshot: two seconds at 60 frames
-- each second.
local FRAMES = 120

-- The text of column 1 starts this far from the left edge of `editor.source`,
-- past the gutter, and `TOP` below its top, in logical pixels, as in the type
-- hover smoketest.
local LEFT = 42.4
local TOP = 6

eguidev.fixture("sandbox.default")
local viewport = eguidev.root
viewport:resize({ inner_size = { x = 1280, y = 800 } })
viewport:wait_capture()

local output = eguidev.widget("output.text"):expect({ value_text_contains = "drew 700 seeds" })
assert(output ~= nil, "the welcome example should have run")
eguidev.widget("action.play"):expect({ label = "Resume" })

local step = eguidev.widget("animation.step")
for _ = 1, FRAMES do
    step:click()
end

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

-- `local seeds = sunflower(700, 6.2)` is line 30 of the welcome example.
hover_name(30, "sunflower")
local hover = eguidev.widget("editor.hover"):expect({ value_text_contains = "-> {Seed}" })
assert(hover ~= nil, "the hover should show the type of sunflower")
-- egui shows the tooltip once the pointer has rested for its delay.
eguidev.widget("editor.tooltip"):wait({ visible = true })

return {
    hover = hover.value_text,
    screenshot = viewport:screenshot({ format = "png", max_dimension = 0 }),
}
