-- fibonacci and friends
local function fib(n)
  if n < 2 then
    return n
  elseif n == 2 then
    return 1
  else
    return fib(n - 1) + fib(n - 2)
  end
end

local greeting, count = "hello" .. " " .. "world", 0
local point = { x = 1, y = 2 ^ 3 ^ 2, { 4, 5 } }

for i = 1, 10 do
  count = count + fib(i) * 2 % 3
end

while count > 0 and not_done do
  count = count - 1
end

local square = function(x) return x * x end
print(greeting, square(count), nil, true, false)
