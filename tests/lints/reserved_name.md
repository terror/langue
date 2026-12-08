# reserved_name

## Reserved

```langue
grammar foo; token eof = /bar/; Baz = eof;
//                 ^^^ error[reserved_name]: `eof` is a reserved name
```

## Reserved mode

```langue
grammar foo; mode default;
//                ^^^^^^^ error[reserved_name]: `default` is a reserved name
```
