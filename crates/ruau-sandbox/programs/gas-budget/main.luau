--!strict
-- This example runs with a small gas budget. Each frame of the
-- animation spends gas from it, and the gas meter fills as it plays.
-- After about four seconds the budget is spent: the VM stops the
-- script in the middle of a frame, so the ring is cut short, and the
-- status reads "out of gas". Press "Add gas" to give the run one more
-- budget. The animation plays on, since the state of the script stays.

-- The frames that each budget paid for, one entry for each budget.
local bars: { number } = { 0 }
local finished = true

canvas.animate(function(time: number, delta: number)
    -- A frame that did not reach its end ran out of gas, so this frame
    -- runs on a new budget.
    if not finished then
        table.insert(bars, 0)
    end
    finished = false
    bars[#bars] += 1

    canvas.clear("#0c0e14")
    -- One bar for each budget, the last six at most.
    local first = math.max(1, #bars - 5)
    for i = first, #bars do
        local y = 236 + (i - first) * 20
        local color = if i == #bars then "#82aaff" else "#3a4d78"
        canvas.rect(40, y, math.min(bars[i] * 1.5, 380), 12, color)
        canvas.text(430, y, tostring(bars[i]), "#8a93a5", 12)
    end
    local clock = string.format("%.1f", time)
    canvas.text(40, 212, `budget {#bars}, {clock} s`, "#8a93a5", 13)

    -- The work that each frame pays for: a ring of 48 dots that turns.
    for i = 1, 48 do
        local angle = time * 1.2 + i * math.pi / 24
        local radius = 72 + 10 * math.sin(time * 3 + i / 2)
        local x = 240 + radius * math.cos(angle)
        local y = 115 + radius * math.sin(angle)
        canvas.circle(x, y, 3.5, canvas.hsl(i * 7.5, 0.65, 0.62))
    end
    finished = true
end)
print("one bar for each gas budget, as long as the frames it paid for")
