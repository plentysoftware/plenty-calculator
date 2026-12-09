# calc-check-p3-calculator-0204: success

- commit: e38108651e288c74ee16f66a6b6df167aa818300
- ref: p3-calculator-0204
- run: https://github.com/plentysoftware/plenty-calculator/actions/runs/48338362013
- time: 2026-12-09T18:53:49Z

## Errors
```
```
## End of the log
```
# Calculator check: org.plentysoftware.calculator.debug

/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):

## Sums

- ok: answers as you type: 200 + 10% shows = 220 before Equals
- ok: 200 + 10% = 220
- ok: 0.1 + 0.2 = 0.3
- ok: carrying on from the answer reads "0.3 +" (screen: ['Earlier: 0.1 + 0.2 = 0.3', '0.3 +'])
- ok: 1 ÷ 0 says it can't divide by 0

## History

- ok: history shows the sums just worked out

## Turned on its side mid-sum

- ok: the screen really turned
- PROBLEM: the sum is still there after turning sideways
- PROBLEM: its answer still shows as you type, sideways
- PROBLEM: no key called 'Equals' on the screen
- PROBLEM: no key called 'History' on the screen
- PROBLEM: sideways, history opens all the way and shows the newest sum
- ok: sideways, Settings opens
- ok: the screen turned back
- PROBLEM: the sum is still there after turning back

## Killed in the background

/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
/home/runner/work/plenty-calculator/plenty-calculator/tools/calc_check.py:221: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  if find(desc="Equals"):
- PROBLEM: the sum is still there after Android closed the app in the background

## A very long sum

- PROBLEM: no key called 'Clear' on the screen
- PROBLEM: no key called 'Clear' on the screen

## Scientific: memory and fractions

- PROBLEM: no mode menu in the top bar (wanted Scientific)

## Converter

- PROBLEM: no mode menu in the top bar (wanted Converter)

## Tools

- PROBLEM: no mode menu in the top bar (wanted Percent and discount)
- PROBLEM: no mode menu in the top bar (wanted Tip and split)
- PROBLEM: no mode menu in the top bar (wanted Date maths)
- PROBLEM: no mode menu in the top bar (wanted Loan and interest)
- PROBLEM: no mode menu in the top bar (wanted Unit price)
- PROBLEM: no mode menu in the top bar (wanted Trip fuel cost)
- PROBLEM: no mode menu in the top bar (wanted Number bases)
- PROBLEM: no mode menu in the top bar (wanted GST)
- PROBLEM: no mode menu in the top bar (wanted Basic)
- PROBLEM: back to Basic from the menu
- ok: no crash
21 problems
```
