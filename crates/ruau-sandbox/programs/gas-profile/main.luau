--!strict
-- Two ways to compute Fibonacci numbers. Run the script, then open the
-- Gas tab: it shows the gas that each line spent. The naive version
-- spends nearly all of it.

local calls = 0

-- Naive recursion computes the same values again and again.
local function slow(n: number): number
    calls += 1
    if n < 2 then
        return n
    end
    return slow(n - 1) + slow(n - 2)
end

-- Memoized recursion computes each value once.
local memo: { [number]: number } = {}
local function fast(n: number): number
    calls += 1
    if n < 2 then
        return n
    end
    if not memo[n] then
        memo[n] = fast(n - 1) + fast(n - 2)
    end
    return memo[n]
end

-- Counts the calls that `f(n)` makes.
local function count(f: (number) -> number, n: number): number
    calls = 0
    table.clear(memo)
    f(n)
    return calls
end

local naive: { number }, memoized: { number } = {}, {}
for n = 1, 20 do
    naive[n], memoized[n] = count(slow, n), count(fast, n)
end

-- A pair of bars for each n: the calls of `slow` in blue, of `fast` in
-- gold. The calls of `slow` grow by a factor of about 1.6 with each n.
-- The gold bars are so short that each gets 2 units at least.
canvas.clear("#0c0e14")
local scale = 290 / naive[20]
for n = 1, 20 do
    local x = 22 * n - 2
    local h1, h2 = naive[n] * scale, math.max(memoized[n] * scale, 2)
    canvas.rect(x, 330 - h1, 9, h1, "#82aaff")
    canvas.rect(x + 9, 330 - h2, 9, h2, "#f2c466")
    canvas.text(x + 2, 336, tostring(n), "#5c6475", 10)
end
canvas.text(20, 16, `slow(20): {naive[20]} calls`, "#82aaff", 13)
canvas.text(20, 34, `fast(20): {memoized[20]} calls`, "#f2c466", 13)
print(`for n = 20, slow makes {naive[20]} calls, fast {memoized[20]}`)
print(`fast(70) = {fast(70)}`)
return naive[20]
