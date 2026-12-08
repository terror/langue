# undefined_mode

## Defined

```langue
grammar foo; mode bar; token baz = /qux/ @push(bar); token quux = /corge/ @mode(default | bar) @pop; Grault = baz quux;
```

## Undefined

```langue
grammar foo; token bar = /baz/ @push(qux); Quux = bar;
//                                   ^^^ error[undefined_mode]: undefined mode `qux`
```
