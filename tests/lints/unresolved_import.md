# unresolved_import

## Unresolved

```langue
grammar foo; import 'bar.langue'; Baz = 'qux';
//                  ^^^^^^^^^^^^ error[unresolved_import]: unresolved import 'bar.langue'
// help: imports are resolved when a grammar is loaded from a file, such as by the `langue` command
```
