--!strict
-- Two ways to compute Fibonacci numbers. Run the script, then open the
-- Gas tab: it shows the gas that each line spent. The naive version
-- spends nearly all of it.

-- Naive recursion computes the same values again and again:
-- `slow(22)` makes 57,313 calls.
local function slow(n: number): number
    if n < 2 then
        return n
    end
    return slow(n - 1) + slow(n - 2)
end

-- Memoized recursion computes each value once: `fast(22)` makes 43
-- calls.
local memo: { [number]: number } = {}
local function fast(n: number): number
    if n < 2 then
        return n
    end
    local known = memo[n]
    if known then
        return known
    end
    local value = fast(n - 1) + fast(n - 2)
    memo[n] = value
    return value
end

local N = 22
print(`slow({N}) = {slow(N)}`)
print(`fast({N}) = {fast(N)}`)
print(`fast(70) = {fast(70)}`)
return fast(N)
