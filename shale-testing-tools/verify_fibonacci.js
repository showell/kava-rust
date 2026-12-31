// verify_fibonacci.js: the fib race's oracle, F(N) in decimal by node's
// BigInt, untimed: node shale-testing-tools/verify_fibonacci.js N
const n = Number(process.argv[2]);
let lo = 0n, hi = 1n;
for (let i = 1; i < n; i++) [lo, hi] = [hi, lo + hi];
console.log((n === 0 ? lo : hi).toString());
