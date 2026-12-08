# annotation_placement

## Immediate

```langue
grammar foo; token bar = /baz/; Qux = bar 'quux' @immediate bar @immediate;
```

## Immediate repetition

```langue
grammar foo; token bar = /baz/; Qux = bar? @immediate;
//                                          ^^^^^^^^^ error[annotation_placement]: `@immediate` cannot be applied to a repetition
```

## Immediate rule

```langue
grammar foo; Bar = 'baz' Qux @immediate; Qux = 'quux';
//                            ^^^^^^^^^ error[annotation_placement]: `@immediate` can only be applied to a token or literal
```

## Item

```langue
grammar foo; token bar = /baz/; Qux = bar @scope;
//                                         ^^^^^ error[annotation_placement]: `@scope` cannot be applied to an item
```

## Mode

```langue
grammar foo; mode bar @inject(baz) @scope;
//                                  ^^^^^ error[annotation_placement]: `@scope` cannot be applied to a mode
```

## Non token item

```langue
grammar foo; kind bar: hoisted; Baz = 'qux' @def(bar);
//                                           ^^^ error[annotation_placement]: `@def` can only be applied to a token
```

## Rule

```langue
grammar foo; Bar @highlight(baz) = 'qux';
//                ^^^^^^^^^ error[annotation_placement]: `@highlight` cannot be applied to a rule
```

## Token

```langue
grammar foo; token bar = /baz/ @scope;
//                              ^^^^^ error[annotation_placement]: `@scope` cannot be applied to a token
```

## Valid

```langue
grammar foo; kind bar: hoisted @unused; token bar = /baz/ @highlight(keyword); Qux @scope @entry = Quux: corge:bar @ref(bar) 'grault'? bar @def(bar, outer); token garply = /waldo/ @inject(fred);
```
