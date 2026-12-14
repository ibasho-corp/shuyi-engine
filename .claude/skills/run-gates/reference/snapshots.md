# Snapshots (insta)

The rule is `shuyi-gates`': read the new snapshot and decide whether the
change is meant. Here a failing snapshot test writes `*.snap.new`, and
`cargo insta accept` takes it once you have; `cargo insta review` is
interactive and won't work here.
