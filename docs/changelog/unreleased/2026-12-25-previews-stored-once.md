## Performance

- **Each preview is on disk once:** the preview cache wrote a photo's latest view a second time, and its grid thumbnail a second and third time, under the names that find the latest picture whatever its settings. Those names are now files of a few bytes that point at the picture, so a full cache holds more photos. Copies from earlier versions are read as before and replaced as photos are rendered again. Discarding a 1:1 preview no longer leaves a copy of it behind (#2295).
