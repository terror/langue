# unknown_annotation

## Known

```langue
grammar foo; token bar = /baz/ @highlight(keyword); Qux @scope @entry = bar;
```

## Rule

```langue
grammar foo; Bar @baz = 'qux';
//                ^^^ error[unknown_annotation]: unknown annotation `baz`
// help: annotations for a rule are `@entry`, `@inline` and `@scope`
```

## Token

```langue
grammar foo; token bar = /baz/ @qux;
//                              ^^^ error[unknown_annotation]: unknown annotation `qux`
// help: annotations for a token are `@contextual`, `@highlight`, `@inject`, `@mode`, `@pop` and `@push`
```
