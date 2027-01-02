# Playback fixture

The short clip is a generated color chart and 440 Hz test signal. It includes H.264 B-frames and AAC audio. No third-party footage or music is included. FFmpeg generated this fixture during development. The player uses the Rust decoder and does not invoke FFmpeg.

To regenerate the two-second test file from this directory, run the command below.

```sh
ffmpeg -f lavfi -i testsrc2=size=160x90:rate=12:duration=2 -f lavfi -i sine=frequency=440:duration=2 -c:v libx264 -bf 3 -preset veryfast -pix_fmt yuv420p -c:a aac -movflags +faststart clock.mp4
```
