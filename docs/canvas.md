# Celer Canvas

Canvas ships with Celer 0.1.2. The macOS adapter uses Metal. Windows x86-64 and Linux x86-64 use raylib 5.5 and desktop OpenGL 3.3. No package install, project manifest or explicit main function is required. The portable adapter shares the retained scene and animation logic. It uses raylib loaders for images, OBJ/MTL and streamed audio. Font selection, lighting, audio formats and frame pacing can differ. Linux needs glibc 2.31 or newer and X11 or XWayland. Cross-built previews still need testing on native desktops.

![Canvas renderer test with two buttons and a shaded cube](canvas-preview.png)

## Draw something

Save the following as `hello.cel` and run `celer run hello.cel`. In Celer Studio, open **Examples → Celer Canvas** or create a **Canvas application** project.

```celer
from canvas import *

window("Hello", 480, 320)
clear(0x141627)
circle(240, 130, 70, 0x966AFF)
text("Hello, Celer!", 170, 230, 24)
```

A static drawing stays visible until you close the window. Coordinates are logical points measured from the top left. Positive Y points down. Shapes are drawn in call order. A circle is positioned by its center. Rectangles, squares, labels and buttons use their top left corner. Use hex colors in 0xRRGGBB format or call `rgb(80, 170, 255, 120)` with an optional alpha from 0 to 255.

## Add interaction

```celer
import canvas as c

c.window("Clicks", 400, 240)
var count = 0
while c.frame():
    c.clear()
    c.text("Clicks: {count}", 130, 58, 26)
    if c.button("Add 1", 130, 128):
        count++
```

Call `window` once. A successful `frame()` starts a fresh drawing and polls input. The next call presents the previous drawing. `frame(fps=120)` requests a higher frame rate. The default is 60. Values 1–240 request a paced loop. Use `frame(0)` or `app.running(0)` to remove the CPU frame delay and disable display synchronization on the Metal layer. The compositor may still throttle access to window drawables. `fps()` reports frames submitted to Metal per second over a wall-clock interval of at least 0.5 seconds. It reads zero until the first sample. The count can differ from the physical display refresh rate. Call `close()` to exit, or use the window close control or Command + W.

Use `time()` for elapsed animation time and `delta()` for motion in seconds since the previous frame. Delta is zero on the first frame and capped at 0.25 seconds after a stall. Use `width()` and `height()` in your loop for responsive layouts.

- `mouse_x()`, `mouse_y()` and `mouse_down()` read the pointer.
- `clicked()` reports a left button release. A button consumes a click that started and ended within its bounds. Draw buttons before checking for unhandled clicks.
- `key("left")` reports a held key. `pressed("space")` fires on the initial press. Use lowercase letters, arrow names, space, enter or escape.

## Combine drawing and editable objects

```celer
from canvas import *

var app = Window("Motion", 560, 320)
var label = Text("Ready", 40, 34, 30)
var ball = Circle(64, 140, 20, 0x73EAD1)
let go = Button("Move", 40, 216)

while app.running():
    clear(0x121321)
    line(64, 140, 480, 140, 0x383852, 6)
    if go.clicked() or pressed("space"):
        label.text = "Moving"
        label.fadeIn(0.25)
        ball.animate(x=480, duration=0.6, easing="easeOut")
    if mouse_down(1):
        ball.stopAnimation()
        ball.x = mouse_x()
        ball.y = mouse_y()
```

A lowercase call like `text()` draws for this frame. An uppercase constructor like `Text()` adds an object to the scene. Create these objects once outside the loop. The scene draws after the immediate layer in creation order. `clear()` resets the immediate layer. Use either `Window` and `app.running()` or `window` and `frame()` for the same event loop.

Use `var` for property writes. Copying a handle refers to the same object. The scene keeps a reference until `remove()`, which invalidates every handle to that object. Use `visible = false` to hide it temporarily. See the [properties](../canvas/objects.txt) and [methods](../canvas/methods.txt). Unmarked properties are floats.

- `animate(x=..., y=..., opacity=..., duration=0.3)` updates only supplied properties. Durations are seconds. Zero applies immediately. Easing choices are `"smooth"`, `"linear"`, `"easeIn"` and `"easeOut"`.
- `fadeIn()` starts at zero opacity. `fadeOut()` ends at zero. `rotateTo(rx, ry, rz, duration)` turns a cube or model in radians. Starting a new transition replaces the previous one on the same property. Call `stopAnimation()` before taking manual control.
- `button.hovered()` tests the pointer. `button.clicked()` stays true during the click frame. Alternatively use `button.onClick(handler)` with a named zero-argument function returning nothing. The callback runs before the loop body. Using both runs both actions. Overlapping buttons give priority to the last visible retained button under both press and release.

## Input

| Action | Keyboard | Mouse |
|---|---|---|
| First frame | `pressed("space")` | `mouse_pressed(0)` |
| Held | `key("left")` | `mouse_down(0)` |
| Release frame | `released("space")` | `mouse_released(0)` |

Button indices are 0 for left (default), 1 for right and 2 for middle. The raw events remain available after a button consumes `clicked()`. A short tap can produce both edges in one frame. `scroll_x()` and `scroll_y()` sum the current frame's wheel or trackpad deltas. Modifier names are `shift`, `ctrl`, `alt` (Option) and `cmd`. Letters follow the keyboard layout. Multiply continuous movement by `delta()` for consistent speed across frame rates.

## Textures, meshes and audio

```celer
import canvas as c

c.window("Assets")
let texture = c.Texture("assets/aurora.png")
var sprite = c.Sprite(texture, 24, 24, 64, 64)
var model = c.Model("assets/prism.obj")
let tap = c.Sound("assets/tap.wav")
while c.frame():
    c.clear()
    c.image(texture, 24, 104, 120, 4)
    model.ry += c.delta()
    if c.mouse_pressed():
        tap.play()
```

Run this alongside the [example assets](../Studio/examples/assets). Studio and `celer run` resolve paths from the entry file. When distributing a standalone executable, ship the assets alongside it and launch in that directory or set `CELER_ASSETS` to the asset directory. The OBJ finds its MTL relative to itself and the MTL finds textures relative to itself.

- Load PNG or JPEG via MetalKit after opening the window. Width and height default to the texture's pixel dimensions in logical points. Sprite angles are radians about the center. Use `image(texture, x, y, flip=true)` to mirror a texture horizontally. The loader builds mipmaps once to filter scaled images.
- For immediate 3D drawing, load `let island = c.Mesh("island.obj")` once after creating the window. Call `c.mesh(island, x, y, z, ry=angle, sx=width, sz=depth)` for each instance. The three rotation angles default to zero radians and the three scale factors default to one. You can draw a HUD over these meshes in the same loop.
- `Model` reads OBJ positions, UVs, positive and negative indices, convex polygon faces, `mtllib`, `usemtl`, `newmtl`, `Kd` and plain `map_Kd` paths. It also reads ASCII and binary STL. The importer uses flat shading, ignores authored normals and does not implement skeletal animation, PBR, MTL map options or transparent mesh sorting. Live instances share textures and immutable mesh buffers. Metal transforms vertices using the current camera and model matrix.
- `Sound(path)` and `Music(path)` each own one AVAudioPlayer. Keep the handle alive. Use a separate handle for overlapping playback. Common macOS formats include WAV, AIFF, MP3 and AAC in M4A. `play()` restarts, `play(repeat=true)` loops, `pause()` and `resume()` preserve position, and `stop()` rewinds. Use `volume(0.5)`, `playing()`, `seek(seconds)` and `duration()`. The soundboard uses the same short click for both players. Supply your own music file for a longer loop.

## Draw in 3D

```celer
import canvas as c

c.window("Spin")
while c.frame():
    c.clear()
    c.cube(0, 0, 0, 2, 0xA779FF, rx=0.4, ry=c.time())
```

The default camera looks from (0, 0, 5) at the origin. Set it with `camera(x, y, z, target_x, target_y, target_z)`. The last three arguments default to zero. Y points up in 3D. Rotation angles are in radians. The vertical field of view is 60 degrees, with near and far planes at 0.05 and 1000 world units. Boxes have simple directional shading. Triangles use the supplied color. The depth buffer handles occlusion between opaque 3D shapes. Draw 2D controls last to place them on top.

## Reference

The [signature list](../canvas/api.txt) is also the source used to build compiler bindings and Studio hints. Numeric coordinates accept float values and exactly representable integers. Use explicit `float(i)` in mixed arithmetic where required by the type checker.

| Topic | Example |
|---|---|
| Shapes, lines, color, text | [Daybreak](../Studio/examples/poster.cel) |
| Buttons and state | [Counter](../Studio/examples/counter.cel) |
| Mouse input and animation | [Orbit](../Studio/examples/orbit.cel) |
| Perspective, keyboard and depth | [Kinetic](../Studio/examples/stage3d.cel) |
| Editable objects and animation | [Motion](../Studio/examples/motion.cel) |
| Textured model and sprite | [Prism](../Studio/examples/prism.cel) |
| Audio and button callbacks | [Soundboard](../Studio/examples/sound.cel) |

Canvas supports one window per process on macOS. The name `canvas` selects the bundled module. Use a relative import such as `import .canvas as local` to access a same-named sibling file.

## Distribution

The compiler embeds the precompiled native adapter. Only programs importing Canvas link Cocoa, Metal, MetalKit, AVFoundation and QuartzCore. A built executable can run without the compiler or the Canvas sources on a compatible Mac. Celer Studio includes the adapter through its bundled compiler and ships two project templates. The public API is experimental.

Run the [renderer checks and benchmark](../benchmarks/canvas/README.md) before distributing a new build.
