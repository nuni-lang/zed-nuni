(source_file
  (value_declaration
    name: (_) @name) @item)

(type_alias
  "type" @context
  "alias" @context
  name: (_) @name) @item

(custom_type
  "type" @context
  name: (_) @name) @item

(variant
  name: (_) @name) @item

(class_declaration
  "class" @context
  name: (_) @name) @item

(class_declaration
  (type_annotation
    name: (_) @name) @item)

(instance_declaration
  "instance" @context
  head: (_) @name) @item

(doc_comment) @annotation
