# duplicate_entry

## Duplicate

```langue
grammar foo; Bar @entry = Qux; Qux @entry = 'baz';
//                                  ^^^^^ error[duplicate_entry]: duplicate `@entry` annotation
```
