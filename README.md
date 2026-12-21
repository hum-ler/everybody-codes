# everybody-codes

## Usage

To run the program against puzzle notes:
```bash
cargo run <EVENT_OR_STORY_NUMBER> <QUEST_NUMBER> <PART_NUMBER> [-n <NOTES_FILE_PATH>]
```

If the `-n` argument is omitted, the program will look for the puzzle notes file at the path: `<EVENT_OR_STORY_NUMBER>/<QUEST_NUMBER>/everybody_codes_e<EVENT_OR_STORY_NUMBER>_q<ZERO_PADDED_QUEST_NUMBER>_p<PART_NUMBER>.txt`. If no such file exists, the program will read from stdin instead.

Notes files are expected to be plain ASCII files with LF EOL.

Examples from the puzzles are included as unit tests:
```bash
cargo test --workspace --lib -- --include-ignored
```
