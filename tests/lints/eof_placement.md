# eof_placement

## Followed by end

```langue
grammar foo; Bar = Baz*; Baz = 'qux' (';' | eof);
```

## Followed by input

```langue
grammar foo; Bar = 'baz' eof 'qux';
//                       ^^^ error[eof_placement]: `eof` is always followed by more input
```
