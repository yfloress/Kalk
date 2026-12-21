# The demo in the README. Run it through record.sh, which gives Kalk a
# throwaway home with made-up courses, once per language.

Set Shell bash
Set FontFamily "JetBrains Mono"
Set FontSize 17
Set Width 1200
Set Height 760
Set Padding 14
Set Framerate 30
Set Theme "Catppuccin Mocha"
Set TypingSpeed 120ms

Hide
Type "clear; kalk"
Enter
Sleep 1s
Show

# Home: where to start, and the semesters on their disc.
Sleep 2.5s
Type "k"
Sleep 1.4s
Type "j"
Sleep 1.8s

# Into the semester, and down to a course one grade away from passing.
Enter
Sleep 1.6s
Type "j"
Sleep 1.2s
Type "j"
Sleep 1.4s

# Entering lands on the next missing grade: type it and it is secured.
Type "l"
Sleep 1.2s
Type "95"
Sleep 700ms
Enter
Sleep 3s

# What if? Try a grade in Physics without saving anything.
Type "h"
Sleep 400ms
Type "k"
Sleep 1s
Type "s"
Sleep 1.2s
Type "l"
Sleep 900ms
Type "88"
Sleep 700ms
Enter
Sleep 2.8s
Type "s"
Sleep 1.2s
Type "hh"
Sleep 2s
