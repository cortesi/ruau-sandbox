-- Hovering a name in the editor shows its type; hovering a diagnostic shows
-- its message.
local vp = eguidev.root

-- The text of column 1 starts this far from the left edge of `editor.source`,
-- past the gutter, and `TOP` below its top, in logical pixels. The record of
-- the editor does not give the origin of its text. The gutter offset holds for
-- a module of fewer than 100 lines.
local LEFT = 42.4
local TOP = 6

-- The one-based line and column of the first `name` outside a comment.
local function find_name(source: string, name: string): (number, number)
    local line = 0
    for text in string.gmatch(source .. "\n", "([^\n]*)\n") do
        line += 1
        local start = string.find(text, name, 1, true)
        local comment = string.find(text, "--", 1, true)
        if start ~= nil and (comment == nil or comment > start) then
            return line, start
        end
    end
    error("no " .. name .. " outside a comment")
end

-- Hovers the middle of `name`, and returns the text of the hover record.
local function hover_name(name: string): string
    local editor = eguidev.widget("editor.source")
    local state = editor:state()
    assert(state ~= nil)
    local line, column = find_name(state.value_text, name)
    -- The text layout of the editor gives the width of a character and the
    -- height of a line. Each row must be one source line: no line wraps.
    local measure = editor:text_measure()
    local _, newlines = string.gsub(state.value_text, "\n", "")
    assert(#measure.lines == newlines + 1, "the lines of the editor should not wrap")
    local row = measure.lines[line]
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
    local hover = eguidev.widget("editor.hover"):expect({ present = true })
    assert(hover ~= nil)
    return hover.value_text
end

-- Lines must not wrap, so give the editor its default width.
eguidev.fixture("sandbox.default")
vp:resize({ inner_size = { x = 1280, y = 800 } })
vp:wait_capture()
local toolbar = eguidev.widget("app.toolbar"):state()
local divider = eguidev.widget("layout.divider"):state()
assert(toolbar ~= nil and divider ~= nil)
eguidev.widget("layout.divider"):drag_to({
    x = (toolbar.rect.min.x + toolbar.rect.max.x) / 2,
    y = (divider.rect.min.y + divider.rect.max.y) / 2,
})

local golden = hover_name("GOLDEN_ANGLE")
assert(golden == "GOLDEN_ANGLE: number", "hover should give the type of GOLDEN_ANGLE, got " .. golden)
local sunflower = hover_name("sunflower")
assert(
    string.find(sunflower, "sunflower", 1, true) == 1 and string.find(sunflower, "Seed", 1, true) ~= nil,
    "hover should give the type of sunflower, got " .. sunflower
)

eguidev.fixture("sandbox.error")
local diagnostic = hover_name("orgin")
assert(
    diagnostic == "Unknown symbol 'orgin'",
    "hover over an error should give only its message, got " .. diagnostic
)

return {
    golden_angle = golden,
    sunflower = sunflower,
    diagnostic = diagnostic,
}
