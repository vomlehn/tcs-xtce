// How a CRC's direction goes with reflectData (undefined 51): refused
// where the readings differ; cancel, tcs-xtce 0's, the two reflections
// cancelling; reflect-once, either reflecting the data once;
// direction-wins, a direction written deciding alone; or reflect-both,
// leastSignificantBitFirst being the usual reflected CRC, reflecting
// the data and the remainder.
was(
    "crc-direction",
    &[
        "reject",
        "cancel",
        "reflect-once",
        "direction-wins",
        "reflect-both",
    ],
    &["cancel"],
)
