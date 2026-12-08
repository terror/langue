# Python, indented with four spaces

def fibonacci(n):
    if n < 2:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)

def collatz(n):
    steps = 0
    while n != 1:
        if n % 2 == 0:
            n = n / 2
        else:
            n = 3 * n + 1
        steps = steps + 1
    return steps

primes = [
    2,
    3,
    5,
]

for prime in primes:
    # comments and blank lines don't change indentation

    print(fibonacci(prime), collatz(prime))
