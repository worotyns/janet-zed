; (defn main [& args] ...)
((par_tup_lit
  .
  (sym_lit) @_def
  (#any-of? @_def "defn" "defn-")
  .
  (sym_lit) @run
  (#eq? @run "main")) @_main
  (#set! tag janet-main))

; (deftest ...) / (test ...) from spork/test and judge
((par_tup_lit
  .
  (sym_lit) @run
  (#any-of? @run "deftest" "test" "test-error" "test-macro")) @_test
  (#set! tag janet-test))
