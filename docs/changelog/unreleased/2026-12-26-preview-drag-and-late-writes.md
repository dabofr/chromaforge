## Performance

- **Fewer preview writes during a slider drag:** a photo's latest-picture alias (and its record) now waits for the picture's series like the picture does, so a drag of 12 renders makes 3 disk writes instead of 25. The record is written with the picture, not before it, and a queued write no longer replaces a later one (#2295).
