"""Chapter 18 lab, part 2: what a rotation costs the people in it. A calculator.
INPUTS from the audit of Chapter 17 (94 pages in 13 weeks, 13 of them urgent). ASSUMPTIONS made for this book: pages fall uniformly through the week;
'night' means 23:00-07:00 (a third of the time); 'out of hours' means anything outside 09:00-18:00 on weekdays."""
WEEKS_PER_YEAR = 52
HOURS_NIGHT = 8 / 24
HOURS_OUT = 1 - (9 * 5) / 168
def rotation(people, pages_per_week, label):
    weeks_primary = WEEKS_PER_YEAR / people                         # one person is primary for one week at a time
    pages = pages_per_week * weeks_primary
    print(f"   {label:<46}{people:>6}{pages_per_week:>9.1f}{weeks_primary:>8.1f}{pages:>7.0f}{pages * HOURS_OUT:>11.0f}{pages * HOURS_NIGHT:>7.0f}")
print("== 1. One person's year as primary on call (secondary adds the same number of weeks, with fewer pages)")
print(f"   {'scenario':<46}{'people':>6}{'pages/wk':>9}{'wks/yr':>8}{'pages':>7}{'out of hrs':>11}{'nights':>7}")
rotation(8, 94 / 13, "before (the Nov-Jan pages)")
rotation(8, 5, "target (five a week)")
rotation(8, 13 / 13, "after (the 13 urgent ones only)")
rotation(4, 94 / 13, "before (the Nov-Jan pages)")
rotation(4, 13 / 13, "after (the 13 urgent ones only)")
print("\n== 2. How many people does a weekly rotation need? (weeks on call per person per year, primary only)")
for n in (3, 4, 6, 8, 10): print(f"   {n:>2} people: {WEEKS_PER_YEAR / n:5.1f} weeks a year as primary, one week in every {n}")
print("\n== 3. The test: can you take a holiday and a bad week in the same year?")
for n in (4, 8): print(f"   rotation of {n}: if two people are away, each remaining person covers {WEEKS_PER_YEAR / (n - 2):.1f} weeks a year")
