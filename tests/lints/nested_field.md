# nested_field

## Nested

```langue
grammar foo; token bar = /baz/; Qux = quux:(corge:bar);
//                                          ^^^^^ error[nested_field]: an element can only have one field
```
