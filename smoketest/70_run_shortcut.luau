-- Cmd/Ctrl+Enter runs the program, from the editor and from elsewhere, and does
-- not change the source.
eguidev.fixture("sandbox.default")
local vp = eguidev.root

local editor = eguidev.widget("editor.source")
local before = editor:expect({ present = true })
assert(before ~= nil)

-- From the editor, with the keyboard focus in the text.
editor:click()
editor:expect({ focused = true })
vp:key("cmd-enter")
local from_editor = eguidev.widget("output.status"):expect({ value = "Run 2 · paused" })
assert(from_editor ~= nil)
editor:expect({ value = before.value_text })

-- Without the keyboard focus.
vp:dismiss_popups()
editor:expect({ focused = false })
vp:key("cmd-enter")
local unfocused = eguidev.widget("output.status"):expect({ value = "Run 3 · paused" })
assert(unfocused ~= nil)
eguidev.widget("output.text"):expect({ value = "drew 700 seeds\nreturn 700" })
editor:expect({ value = before.value_text })

return {
    from_editor = from_editor.value_text,
    unfocused = unfocused.value_text,
}
