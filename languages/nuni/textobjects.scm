(value_declaration
  body: (_) @function.inside) @function.around

(lambda
  body: (_) @function.inside) @function.around

[
  (type_alias)
  (custom_type)
  (class_declaration)
  (instance_declaration)
] @class.around

[ (line_comment) (block_comment) (doc_comment) ] @comment.inside
(line_comment)+ @comment.around
