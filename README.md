<h1 align="center">Livestream Studio - Live Multi-Camera Production Software for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2ea44f?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Livestream Studio - live switching software, multi-camera production, broadcast mixer, scene transitions</i></p>

<p align="center"><img src="./assets/cover.png" alt="Livestream Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Open Install Guide</h2>
​
<p align="center">
  <a href="https://riverteam1990.github.io/livestream-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Livestream Studio

Livestream Studio is video production software for Windows from Livestream, used to mix multiple camera feeds with live switching and scene transitions during a broadcast. It combines input capture, a switcher, graphics overlays, and streaming output in a single desktop application.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core Intel Core i5 | Intel Core i7 or better, 8th gen+ |
| RAM | 8 GB | 16 GB |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU, 4 GB VRAM or more |
| Storage | 20 GB free space | SSD with 100 GB free for recordings |
| Network | 5 Mbps upload | 10 Mbps upload, wired Ethernet |

## Recipes

### Recipe N: 1: Add and arrange camera inputs

Goal: get all your physical cameras showing up as numbered sources before you go live.

1. Open the Inputs panel and click Add Input.
2. Choose your capture type (SDI, HDMI capture card, NDI, or webcam) and select the device.
3. Set resolution and frame rate to match the camera output.
4. Drag inputs into the order you want them to appear in the switcher preview row.

**Gotcha:** Mixing frame rates across inputs forces a conversion that can add a frame of latency, so set every camera to the same rate where possible.

### Recipe N: 2: Build a scene with picture-in-picture

Goal: create a layered layout so a host and a guest appear in one shot.

1. Click Add Scene and open the scene editor.
2. Add two Layer slots, then assign a camera input to each layer.
3. Drag the corner handles to size and position the smaller layer.
4. Name the scene and save it to the scene grid.

**Gotcha:** Resizing a layer after assigning it can crop the source rather than scale it, so check the scale field if the image looks zoomed.

### Recipe N: 3: Set up a live transition between scenes

Goal: switch between two scenes with a clean crossfade or cut on air.

1. Load your first scene into the Preview bus and your second into Program.
2. Open the Transition controls and pick a type, such as Cut, Crossfade, or a wipe.
3. Set the transition duration in the timing field.
4. Press Take to send the Preview scene to Program.

**Gotcha:** Transitions only work between Preview and Program, so assign your next scene to Preview first or the Take button will not fire.

### Recipe N: 4: Add a lower-third graphic over live video

Goal: overlay a name and title banner without interrupting the program feed.

1. In the Graphics panel, click Add Layer and choose Title or Image.
2. Type the text, pick a template, and position the banner in the lower third of the frame.
3. Assign the graphic to an overlay channel that is not already in use.
4. Toggle the overlay on to key it over Program.

**Gotcha:** Overlay channels default to fully transparent, so if your graphic does not appear, raise its opacity slider before toggling.
​
### Recipe N: 5: Record the program and start a stream

Goal: capture a local master file while pushing the same feed to a streaming destination.

1. Open the Stream and Record settings and add your RTMP server URL and stream key.
2. Choose a recording path and a container such as MP4 or MKV.
3. Set the encoder bitrate to match your upload bandwidth.
4. Click Go Live, then confirm recording is running in the status bar.

**Gotcha:** Recording to MP4 leaves an unplayable file if the app crashes, so use MKV for long sessions and remux afterward.

### Recipe N: 6: Route audio from mics and mix levels

Goal: balance host microphones, guest audio, and media playback for broadcast.
​
1. Open the Audio Mixer and confirm each input is assigned to an audio channel.
2. Enable the mic inputs and set gain so peaks sit around -12 dB.
3. Adjust faders per channel and link stereo pairs where needed.
4. Enable the master output and monitor through headphones before going live.

**Gotcha:** Embedded HDMI or SDI audio arrives with the video input, so route it separately or you may capture the same mic twice.

## FAQ

### How do I bring an NDI camera into Livestream Studio?
Click Add Input, choose NDI as the source type, and the camera should appear in the discovered devices list on the same network. If it does not list, confirm the NDI sender is running and both machines are on the same subnet.

### Can I assign keyboard shortcuts to scenes and transitions?
Yes. Open Settings, go to the Shortcuts tab, and bind keys to scene selection, Take, and overlay toggles. Confirm the binding does not collide with an existing system or app shortcut.

### What file format should I use for recording a long broadcast?
Use MKV for anything over roughly an hour, since it survives an unexpected shutdown better than MP4. You can remux the MKV to MP4 afterward without re-encoding.

### How do I lower latency between my camera and the program output?
Reduce buffering on the input, match frame rates, and avoid unnecessary format conversion in the input settings. Capture cards with hardware passthrough usually show less delay than USB webcams.

## Notes

Livestream Studio is a product of Livestream (Vimeo). Windows, DirectX, and NDI are trademarks of their respective owners. Feature availability and hardware behavior can differ by release and capture device, so verify against the installed version.

<!-- m:a70e23571a -->
