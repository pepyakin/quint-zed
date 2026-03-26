(operator_definition
  rhs: (_) @function.inside) @function.around

(module_definition
  "{" (_)* @class.inside "}") @class.around

(comment)+ @comment.around
