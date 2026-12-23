# shader_tool

A port of `source/blender/gpu/shader_tool` (v5.3.1): the compiler that lowers BSL, the C++-like language EEVEE and
the material nodes are written in, to GLSL. Ours adds a WGSL writer, so that wgpu can run the same shaders.

## The two compilers of the original
The tool holds two compilers, and a file's name and folder pick one (`shader_tool.cc`, `SourceProcessor::convert`):
- the **legacy** one (`convert_bsl_legacy`): text steps over tokens and scopes, for `.glsl` files and a few headers;
- the **newer** one (`convert_bsl`, the `bsl/` folder): a grammar, a symbol table, a type checker and a code writer,
  for `.bsl.hh` files of gpu, draw, EEVEE, workbench, overlay, select and grease pencil. Its output begins with
  `#define BSL_530`.

Of the 727 lowered sources a 5.3.1 release build carries, 394 come from the newer compiler (120 of the 121 material
node files, 183 of the 191 EEVEE and draw files) and the rest from the legacy one.

## The check
`tests/reference.rs`: the release build carries each lowered source as plain text; we lower the same files and compare
to the letter. The table (equal, differing with the first difference, not lowered) is the parity number.

A release build has no text of the metadata and the create infos, so those are compared by hash with what the
original's own tool wrote for the same files (`tests/data/reference_metadata.txt`; the head of `reference.rs` says how
to compare the texts themselves). The other tests are the original's own, text for text.

## WGSL: decisions
WGSL is written from the newer compiler's typed tree (symbols and types known), not translated from GLSL text.
WGSL has no preprocessor, so it is written per shader (its sources joined, its defines applied), not per file.
Checked against naga 30.0.2, which wgpu uses.

| Subject | What we do |
|---|---|
| Templates | Instantiated by the tool before any writer, as in the original; WGSL sees instances under the tool's own names. |
| References, out parameters | `T &x` becomes `ptr<function, T>`, the call passes `&x`. naga lacks `unrestricted_pointer_parameters`, so an argument that is a member, an element or a swizzle goes through a temporary: copied in, passed, copied back in the original's order. Reference variables are lowered by the tool itself. |
| Overloads | User functions with one name and several signatures get the parameter types appended (`name__f32_vec3f`); a name used once stays. The type checker picks the overload at each call. `[[node]]` functions export their WGSL name beside the original one for the material code writer. |
| Samplers | A combined sampler becomes a texture and a sampler (`x_tex`, `x_samp`), as two bindings and as two parameters; `texelFetch` takes the texture alone; shadow samplers become `texture_depth_*` with `sampler_comparison`. |
| Storage images | `texture_storage_*<format, access>` with `textureLoad`/`textureStore`; read-write needs wgpu's native format features, asked for at device creation. |
| Push constants | One uniform buffer per shader in std140 layout, not wgpu's push constants (too small, native only). |
| Specialization constants | `override` declarations set at pipeline creation; where one sizes an array or is used where naga wants a constant, a `const` written at that shader's generation. Each case is listed by the writer. |
| Matrices | Column major on both sides, same constructors. `mat3` in a buffer: 16-byte columns in std140 and in WGSL alike. `vec3` members follow std140 on both sides; `bool` in shared structs is `u32`. |
| `?:` | `select()` only when both arms are constants or plain reads; otherwise a temporary and `if`/`else`, so only one arm runs. |
| Writing to a swizzle | Per component assignments from a temporary. |
| Implicit conversions, `++` in expressions, comma | Made explicit from the types; statements split. |
| Preprocessor | `#if` blocks resolved with the shader's defines before writing; macros with arguments expanded. |

Not in WGSL, each with its plan (the writer stops with the item's name rather than write something else):
- **Derivatives outside fragment shaders**: a function using them is written per stage; the non-fragment form takes
  the original's own fallback where it has one, and is an error naming the function where it has none.
- **Atomics on images** (`imageAtomic*`): a storage buffer of `atomic<u32>` laid out as the image, bound in its
  place; the shaders that use them are listed.
- **16-bit types**: locals widen to 32 bits; a shared struct with 16-bit members is packed into `u32` words by
  written accessors. `f16` only where the device has it (`enable f16`).

## Generated code: when
Material shaders are written at run time (the node tree's code exists only then), so the tool is part of the program
in any case. Whether the fixed shaders are also lowered at build time or their output committed is decided with the
measured times once the port runs (see the handover of this branch).
