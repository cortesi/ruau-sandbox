-- Cmd/Ctrl+Enter runs the program, from the editor and from elsewhere, and does
-- not change the source.
-- The number of the last run, which the app does not show.
local function run_number(): number
    return eguidev.diagnostic("sandbox.state").last_run.number
end

eguidev.fixture("sandbox.default")
local vp = eguidev.root

local editor = eguidev.widget("editor.source")
local before = editor:expect({ present = true })
assert(before ~= nil)

-- From the editor, with the keyboard focus in the text.
editor:click()
editor:expect({ focused = true })
vp:key("cmd-enter")
local from_editor = run_number()
assert(from_editor == 2, "the shortcut should run the program")
editor:expect({ value = before.value_text })

-- Without the keyboard focus.
vp:dismiss_popups()
editor:expect({ focused = false })
vp:key("cmd-enter")
local unfocused = run_number()
assert(unfocused == 3, "the shortcut should run the program")
eguidev.widget("output.text"):expect({ value = "drew 700 seeds\nreturn 700" })
editor:expect({ value = before.value_text })

return {
    from_editor = from_editor,
    unfocused = unfocused,
}
