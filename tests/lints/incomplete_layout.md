# incomplete_layout

## Complete

```langue
grammar foo; layout bar: indent; layout baz: dedent; Qux = bar baz;
```

## Incomplete

```langue
grammar foo; layout bar: indent; Baz = bar;
//                  ^^^ error[incomplete_layout]: `indent` layout token without a `dedent` layout token
// help: declare one, such as `layout dedent: dedent;`
```
