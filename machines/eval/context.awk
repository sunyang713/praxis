# Writes a case's context: each premise in the file's order, then the conclusion, as SPEC's
# "The context" gives the context of a claim with premises. A line that begins with `#` is a
# comment, and a line that begins with `conclusion: ` is the conclusion. Run under LC_ALL=C,
# so that length counts bytes.
/^#/ || /^$/ { next }
/^conclusion: / { conclusion = substr($0, 13); next }
{ printf "premise %d\n%s", length($0), $0 }
END { if (conclusion != "") printf "conclusion %d\n%s", length(conclusion), conclusion }
