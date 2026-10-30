(par_tup_lit
  .
  (sym_lit) @_def
  (#any-of? @_def "defn" "defn-" "defmacro" "defmacro-" "varfn" "fn")
  .
  (_)
  (_)+ @function.inside) @function.around

(comment)+ @comment.around
