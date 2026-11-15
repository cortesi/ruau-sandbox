--!strict
-- The host gives each run a work budget, counted in gas. Each
-- instruction that the VM executes spends gas, and when the budget is
-- spent the VM ends the script with an error. A host can run a script
-- it does not trust without the risk of a hang.

-- This loop is meant to stop at 10, but `i` counts 1, 3, 5, ... and
-- steps over 10. It would never end by itself.
local i = 1
local steps = 0
print("counting to 10 in steps of 2...")
canvas.clear("#0c0e14")
canvas.text(50, 90, "one dot for each 100,000 steps", "#8a93a5", 13)
while i ~= 10 do
    i += 2
    steps += 1
    -- The dots stay on the canvas after the budget ends the loop: the
    -- run did real work before it stopped.
    if steps % 100000 == 0 then
        local n = steps // 100000 - 1
        local x, y = 50 + n % 20 * 20, 130 + n // 20 * 20
        canvas.circle(x, y, 6, canvas.hsl(200 + 2 * n, 0.6, 0.6))
    end
end
print("not reached")
