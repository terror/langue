# duplicate_layout

## Duplicate

```langue
grammar foo; layout bar: newline; layout baz: newline;
//                  ^^^ label: first declared here
//                                       ^^^ error[duplicate_layout]: duplicate `newline` layout token
```
