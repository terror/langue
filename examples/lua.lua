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
local point = { x = 1, y = -2 ^ 3 ^ 2, [1 + 1] = { 4, 5 } }

function point.move(self, dx, ...)
  self.x = self.x + dx
  return self
end

for i = 1, 10, 2 do
  count = count + fib(i) * 2 % 3
end

for key, value in pairs(point) do
  print(key, value)
end

local done = false

while count > 0 and not done do
  count = count - 1
  if #point == 0 then break end
end

repeat
  count = count + 1
until count >= 3;

local square = function(x) return x * x end
point:move(1)[1].x = square(count)
print(greeting, square(count), nil, true, false)
