(comment) @comment
(string) @string
(escape_sequence) @string.escape

(int_literal) @number
(bool_literal) @boolean
(well_known_set) @type.builtin

[
  "module"
  "import"
  "from"
  "export"
  "as"
  "type"
  "assume"
  "const"
  "var"
  "val"
  "def"
  "pure"
  "action"
  "temporal"
  "nondet"
  "run"
  "if"
  "else"
  "match"
  "all"
  "any"
] @keyword

[
  "and"
  "or"
  "iff"
  "implies"
] @operator

[
  "-"
  "+"
  "*"
  "/"
  "%"
  "<"
  "<="
  "="
  "=="
  "!="
  "=>"
  ">"
  ">="
  "^"
  "->"
  "."
  "..."
  "'"
] @operator

[
  ";"
  ","
  ":"
] @punctuation.delimiter

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

(type_alias (qualified_identifier) @type)
(type (qualified_identifier) @type)
(polymorphic_type (type (qualified_identifier) @type.parameter))
(variant_constructor (qualified_identifier) @variant)

(constant_declaration (qualified_identifier) @constant)
(variable_definition (qualified_identifier) @variable)
(assumption (qualified_identifier) @variable)

(import (import_segment (qualified_identifier) @module))
(export (qualified_identifier) @module)

(operator_definition
  name: (qualified_identifier) @function
  arguments: (typed_argument_list))

(operator_definition
  name: (qualified_identifier) @variable
  !arguments)

(operator_application
  operator: (qualified_identifier) @function)
