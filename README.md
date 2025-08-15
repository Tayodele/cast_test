### Deserialize rust test

I always assumed due to the way rust handles memory, that it would be faster to deserialize a struct from a slice of bytes than to deserialize it from a pointer to a struct.

This is not the case.

```bash
cargo run --release
```

safe_read.txt is the assembly output of the safe read.
unsafe_read.txt is the assembly output of the unsafe read.

The safe read i requires 581 lines of assembly, while the unsafe read requires 129 lines of assembly.
