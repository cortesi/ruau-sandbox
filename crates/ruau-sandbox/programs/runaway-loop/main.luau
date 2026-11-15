--!strict
-- The host gives each run a work budget, counted in gas. Each
-- instruction that the VM executes spends gas, and when the budget is
-- spent the VM ends the script with an error. A host can run a script
-- it does not trust without the risk of a hang.

-- This loop is meant to stop at 10, but `i` counts 1, 3, 5, ... and
-- steps over 10. It would never end by itself.
local i = 1
print("counting to 10 in steps of 2...")
while i ~= 10 do
    i += 2
end
print("not reached")
